use std::collections::{HashMap, HashSet};

use countimo_types::DocStatus;

use crate::error::CoreTaxError;
use crate::types::{
    NsfpAllocationCandidate, NsfpAllocationPlan, NsfpAllocationPolicy, NsfpAssignment,
    NsfpCustomerFilter, NsfpPoolEntry, NsfpSkipReason, SkippedNsfpCandidate,
    TaxInvoiceNumberStatus, UnassignedNsfpCandidate,
};

pub(crate) fn plan_nsfp_allocation_impl(
    pool: &[NsfpPoolEntry],
    candidates: &[NsfpAllocationCandidate],
    policy: &NsfpAllocationPolicy,
) -> Result<NsfpAllocationPlan, CoreTaxError> {
    if policy.company.trim().is_empty() {
        return Err(CoreTaxError::NsfpAllocation(
            "nama perusahaan pada kebijakan alokasi NSFP tidak boleh kosong".to_owned(),
        ));
    }

    // 1. Collect & deterministically sort available NSFP pool slots for this company.
    let mut available_pool: Vec<&NsfpPoolEntry> = pool
        .iter()
        .filter(|slot| {
            slot.company == policy.company
                && slot.status == TaxInvoiceNumberStatus::Available
                && !slot.is_invoice_cancelled
                && slot
                    .linked_si
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                && !slot.tax_invoice_number.trim().is_empty()
                && !slot.tax_invoice_number_formatted.trim().is_empty()
        })
        .collect();

    available_pool.sort_by(|a, b| {
        a.tax_invoice_number_formatted
            .trim()
            .cmp(b.tax_invoice_number_formatted.trim())
            .then_with(|| a.tax_invoice_number.trim().cmp(b.tax_invoice_number.trim()))
            .then_with(|| a.pool_id.cmp(&b.pool_id))
    });

    // Deduplicate both formatted and raw NSFP numbers (trimmed) so the same NSFP can never be assigned twice.
    let mut seen_formatted = HashSet::new();
    let mut seen_raw = HashSet::new();
    available_pool.retain(|slot| {
        let fmt_key = slot.tax_invoice_number_formatted.trim();
        let raw_key = slot.tax_invoice_number.trim();
        if seen_formatted.contains(fmt_key) || seen_raw.contains(raw_key) {
            false
        } else {
            seen_formatted.insert(fmt_key);
            seen_raw.insert(raw_key);
            true
        }
    });

    // 2. Partition candidate invoices into eligible vs skipped, checking for duplicate candidate IDs.
    let mut seen_candidate_ids = HashSet::new();
    let mut eligible: Vec<&NsfpAllocationCandidate> = Vec::new();
    let mut skipped_invoices: Vec<SkippedNsfpCandidate> = Vec::new();

    for cand in candidates {
        if cand.sales_invoice_id.trim().is_empty() {
            return Err(CoreTaxError::NsfpAllocation(
                "kandidat alokasi NSFP memiliki sales_invoice_id kosong".to_owned(),
            ));
        }
        if !seen_candidate_ids.insert(cand.sales_invoice_id.as_str()) {
            return Err(CoreTaxError::NsfpAllocation(format!(
                "duplikat kandidat faktur penjualan '{}' dalam rencana alokasi NSFP",
                cand.sales_invoice_id
            )));
        }

        if cand.company != policy.company {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::DifferentCompany,
            });
            continue;
        }
        if cand.docstatus != DocStatus::Submitted {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::NotSubmitted,
            });
            continue;
        }
        if cand
            .existing_tax_invoice_number
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
        {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::AlreadyHasTaxInvoiceNumber,
            });
            continue;
        }
        if policy.exclude_returns && cand.is_return {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::ReturnInvoiceExcluded,
            });
            continue;
        }
        if policy.exclude_opening_entries && cand.is_opening_entry {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::OpeningEntryExcluded,
            });
            continue;
        }
        let customer_ok = match policy.customer_filter {
            NsfpCustomerFilter::All => true,
            NsfpCustomerFilter::PkpOnly => cand.customer_pkp,
            NsfpCustomerFilter::NonPkpOnly => !cand.customer_pkp,
        };
        if !customer_ok {
            skipped_invoices.push(SkippedNsfpCandidate {
                sales_invoice_id: cand.sales_invoice_id.clone(),
                reason: NsfpSkipReason::CustomerFilterMismatch,
            });
            continue;
        }

        eligible.push(cand);
    }

    // Deterministic ordering of skipped & eligible invoices.
    skipped_invoices.sort_by(|a, b| a.sales_invoice_id.cmp(&b.sales_invoice_id));
    eligible.sort_by(|a, b| {
        a.posting_date
            .cmp(&b.posting_date)
            .then_with(|| a.sales_invoice_id.cmp(&b.sales_invoice_id))
    });

    // 3. Pair eligible invoices deterministically with sorted NSFP pool slots.
    let mut assignments = Vec::new();
    let mut unassigned_invoices = Vec::new();
    let mut pool_idx = 0usize;
    let mut customer_slots: HashMap<&str, &NsfpPoolEntry> = HashMap::new();

    for cand in eligible {
        let cust_key = cand.customer.trim();
        let assigned_slot: Option<&NsfpPoolEntry> =
            if policy.assign_one_per_customer && !cust_key.is_empty() {
                if let Some(existing_slot) = customer_slots.get(cust_key) {
                    Some(*existing_slot)
                } else if let Some(next_slot) = available_pool.get(pool_idx).copied() {
                    pool_idx += 1;
                    customer_slots.insert(cust_key, next_slot);
                    Some(next_slot)
                } else {
                    None
                }
            } else if let Some(next_slot) = available_pool.get(pool_idx).copied() {
                pool_idx += 1;
                Some(next_slot)
            } else {
                None
            };

        match assigned_slot {
            Some(slot) => {
                assignments.push(NsfpAssignment {
                    sales_invoice_id: cand.sales_invoice_id.clone(),
                    customer: cand.customer.clone(),
                    posting_date: cand.posting_date,
                    pool_id: slot.pool_id.clone(),
                    tax_invoice_number: slot.tax_invoice_number.trim().to_owned(),
                    tax_invoice_number_formatted: slot
                        .tax_invoice_number_formatted
                        .trim()
                        .to_owned(),
                });
            }
            None => {
                unassigned_invoices.push(UnassignedNsfpCandidate {
                    sales_invoice_id: cand.sales_invoice_id.clone(),
                    posting_date: cand.posting_date,
                    reason: "stok nomor faktur pajak (NSFP) tersedia tidak mencukupi".to_owned(),
                });
            }
        }
    }

    if policy.fail_on_shortage && !unassigned_invoices.is_empty() {
        return Err(CoreTaxError::NsfpAllocation(format!(
            "stok NSFP tidak mencukupi untuk perusahaan '{}': {} faktur tidak mendapat nomor",
            policy.company,
            unassigned_invoices.len()
        )));
    }

    Ok(NsfpAllocationPlan {
        company: policy.company.clone(),
        assignments,
        unassigned_invoices,
        skipped_invoices,
        remaining_pool_count: available_pool.len().saturating_sub(pool_idx),
    })
}
