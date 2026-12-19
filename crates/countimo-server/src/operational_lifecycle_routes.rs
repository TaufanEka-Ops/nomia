//! Operational module lifecycle (`Tahap 3-C`): timesheet labor-cost rollups plus
//! `maintenance_visit` and `maintenance_schedule` status lifecycle.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use countimo_types::AuthPrincipal;
use rust_decimal::Decimal;
use sqlx::{PgConnection, Row};

use crate::ServerError;
use crate::lifecycle::{CancelOutcome, SubmitOutcome, ensure_company_allowed};

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

pub(crate) fn is_operational_voucher_slug(slug: &str) -> bool {
    matches!(
        slug,
        "timesheet" | "maintenance_visit" | "maintenance_schedule"
    )
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "timesheet" => "doc_timesheet",
        "maintenance_visit" => "doc_maintenance_visit",
        "maintenance_schedule" => "doc_maintenance_schedule",
        other => panic!("slug operasional tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "timesheet" => "Timesheet",
        "maintenance_visit" => "Maintenance Visit",
        "maintenance_schedule" => "Maintenance Schedule",
        other => panic!("slug operasional tidak dikenal: {other}"),
    }
}

fn date_expr_for_slug(slug: &str) -> &'static str {
    match slug {
        "timesheet" => "start_date",
        "maintenance_visit" => "mntc_date",
        "maintenance_schedule" => "transaction_date",
        other => panic!("slug operasional tidak dikenal: {other}"),
    }
}

async fn load_company_status(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<(String, Option<NaiveDate>, i16), ServerError> {
    let table = parent_table_for_slug(slug);
    let date_expr = date_expr_for_slug(slug);
    let row = sqlx::query(&format!(
        "SELECT company, {date_expr} AS doc_date, docstatus FROM \"{table}\" \
         WHERE name = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
    let company: Option<String> = row.try_get("company")?;
    let company =
        company.ok_or_else(|| validation(format!("dokumen '{name}' tidak memiliki company")))?;
    Ok((company, row.try_get("doc_date")?, row.try_get("docstatus")?))
}

async fn set_docstatus(
    conn: &mut PgConnection,
    table: &str,
    name: &str,
    docstatus: i16,
    modified_by: &str,
) -> Result<(), ServerError> {
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET docstatus = $2, modified = NOW(), modified_by = $3 WHERE name = $1"
    ))
    .bind(name)
    .bind(docstatus)
    .bind(modified_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub(crate) async fn submit_operational_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let (company, _doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus draft)"
        )));
    }
    match slug {
        "timesheet" => submit_timesheet(&mut *conn, &company, name).await?,
        "maintenance_visit" | "maintenance_schedule" => {
            sqlx::query(&format!(
                "UPDATE \"{}\" SET status = 'Submitted', modified = NOW() WHERE name = $1",
                parent_table_for_slug(slug)
            ))
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        _ => unreachable!("slug operasional sudah disaring"),
    }
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        1,
        &principal.user_id,
    )
    .await?;
    Ok(SubmitOutcome {
        voucher_type: voucher_type_for_slug(slug).to_owned(),
        voucher_no: name.to_owned(),
        stock_ledger_entries: 0,
        gl_entries: 0,
        repost_queued: 0,
    })
}

pub(crate) async fn cancel_operational_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let (company, _doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    match slug {
        "timesheet" => cancel_timesheet(&mut *conn, &company, name).await?,
        "maintenance_visit" | "maintenance_schedule" => {
            sqlx::query(&format!(
                "UPDATE \"{}\" SET status = 'Cancelled', modified = NOW() WHERE name = $1",
                parent_table_for_slug(slug)
            ))
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        _ => unreachable!("slug operasional sudah disaring"),
    }
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        2,
        &principal.user_id,
    )
    .await?;
    Ok(CancelOutcome {
        voucher_type: voucher_type_for_slug(slug).to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: 0,
        reversed_gl: 0,
    })
}

async fn submit_timesheet(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<(), ServerError> {
    let header = sqlx::query(
        "SELECT parent_project, exchange_rate, start_date, end_date \
         FROM doc_timesheet WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Timesheet '{name}' tidak ditemukan")))?;
    let parent_project = nonempty(header.try_get("parent_project")?);
    let exchange_rate: Decimal = header
        .try_get::<Option<Decimal>, _>("exchange_rate")?
        .filter(|rate| *rate > Decimal::ZERO)
        .unwrap_or(Decimal::ONE);
    let rows = sqlx::query(
        "SELECT name, hours, is_billable, costing_rate, billing_rate, project, task \
         FROM doc_timesheet_detail \
         WHERE parent = $1 AND parentfield = 'time_logs' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Err(validation("Timesheet harus memiliki minimal satu time log"));
    }

    let mut total_hours = Decimal::ZERO;
    let mut total_billable_hours = Decimal::ZERO;
    let mut total_costing = Decimal::ZERO;
    let mut total_billable = Decimal::ZERO;
    let mut base_total_costing = Decimal::ZERO;
    let mut base_total_billable = Decimal::ZERO;
    let mut project_rollup: BTreeMap<String, (Decimal, Decimal, Decimal)> = BTreeMap::new();
    let mut task_rollup: BTreeMap<String, (Decimal, Decimal, Decimal)> = BTreeMap::new();

    for row in rows {
        let row_name: String = row.try_get("name")?;
        let hours: Decimal = row.try_get("hours")?;
        if hours < Decimal::ZERO {
            return Err(validation(format!(
                "jam time log '{row_name}' tidak boleh negatif"
            )));
        }
        let is_billable: bool = row.try_get("is_billable")?;
        let costing_rate: Decimal = row
            .try_get::<Option<Decimal>, _>("costing_rate")?
            .unwrap_or(Decimal::ZERO);
        let billing_rate: Decimal = row
            .try_get::<Option<Decimal>, _>("billing_rate")?
            .unwrap_or(Decimal::ZERO);
        let costing_amount = (hours * costing_rate).round_dp(9);
        let billing_amount = if is_billable {
            (hours * billing_rate).round_dp(9)
        } else {
            Decimal::ZERO
        };
        let base_costing = (costing_amount * exchange_rate).round_dp(9);
        let base_billing = (billing_amount * exchange_rate).round_dp(9);
        sqlx::query(
            "UPDATE doc_timesheet_detail \
             SET costing_amount = $2, billing_amount = $3, base_costing_amount = $4, \
                 base_billing_amount = $5, modified = NOW() \
             WHERE name = $1",
        )
        .bind(&row_name)
        .bind(costing_amount)
        .bind(billing_amount)
        .bind(base_costing)
        .bind(base_billing)
        .execute(&mut *conn)
        .await?;
        total_hours += hours;
        if is_billable {
            total_billable_hours += hours;
        }
        total_costing += costing_amount;
        total_billable += billing_amount;
        base_total_costing += base_costing;
        base_total_billable += base_billing;

        let project = nonempty(row.try_get("project")?).or_else(|| parent_project.clone());
        let task = nonempty(row.try_get("task")?);
        if let Some(project) = project {
            let slot = project_rollup.entry(project).or_insert((
                Decimal::ZERO,
                Decimal::ZERO,
                Decimal::ZERO,
            ));
            slot.0 += hours;
            slot.1 += costing_amount;
            slot.2 += billing_amount;
        }
        if let Some(task) = task {
            let slot =
                task_rollup
                    .entry(task)
                    .or_insert((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
            slot.0 += hours;
            slot.1 += costing_amount;
            slot.2 += billing_amount;
        }
    }

    sqlx::query(
        "UPDATE doc_timesheet SET \
            total_hours = $2, total_billable_hours = $3, \
            total_costing_amount = $4, total_billable_amount = $5, \
            base_total_costing_amount = $6, base_total_billable_amount = $7, \
            status = 'Submitted', modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(total_hours)
    .bind(total_billable_hours)
    .bind(total_costing)
    .bind(total_billable)
    .bind(base_total_costing)
    .bind(base_total_billable)
    .execute(&mut *conn)
    .await?;

    for (project, (hours, costing, billing)) in project_rollup {
        sqlx::query(
            "UPDATE doc_project SET \
                actual_time = COALESCE(actual_time, 0) + $3, \
                total_costing_amount = COALESCE(total_costing_amount, 0) + $4, \
                total_billable_amount = COALESCE(total_billable_amount, 0) + $5, \
                modified = NOW() \
             WHERE name = $1 AND company = $2",
        )
        .bind(&project)
        .bind(company)
        .bind(hours)
        .bind(costing)
        .bind(billing)
        .execute(&mut *conn)
        .await?;
    }
    for (task, (hours, costing, billing)) in task_rollup {
        sqlx::query(
            "UPDATE doc_task SET \
                actual_time = COALESCE(actual_time, 0) + $3, \
                total_costing_amount = COALESCE(total_costing_amount, 0) + $4, \
                total_billing_amount = COALESCE(total_billing_amount, 0) + $5, \
                modified = NOW() \
             WHERE name = $1 AND (company = $2 OR company IS NULL OR company = '')",
        )
        .bind(&task)
        .bind(company)
        .bind(hours)
        .bind(costing)
        .bind(billing)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn cancel_timesheet(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<(), ServerError> {
    let rows = sqlx::query(
        "SELECT hours, is_billable, costing_amount, billing_amount, project, task \
         FROM doc_timesheet_detail \
         WHERE parent = $1 AND parentfield = 'time_logs' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut project_rollup: BTreeMap<String, (Decimal, Decimal, Decimal)> = BTreeMap::new();
    let mut task_rollup: BTreeMap<String, (Decimal, Decimal, Decimal)> = BTreeMap::new();
    for row in rows {
        let hours: Decimal = row.try_get("hours")?;
        let costing: Decimal = row
            .try_get::<Option<Decimal>, _>("costing_amount")?
            .unwrap_or(Decimal::ZERO);
        let billing: Decimal = row
            .try_get::<Option<Decimal>, _>("billing_amount")?
            .unwrap_or(Decimal::ZERO);
        if let Some(project) = nonempty(row.try_get("project")?) {
            let slot = project_rollup.entry(project).or_insert((
                Decimal::ZERO,
                Decimal::ZERO,
                Decimal::ZERO,
            ));
            slot.0 += hours;
            slot.1 += costing;
            slot.2 += billing;
        }
        if let Some(task) = nonempty(row.try_get("task")?) {
            let slot =
                task_rollup
                    .entry(task)
                    .or_insert((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
            slot.0 += hours;
            slot.1 += costing;
            slot.2 += billing;
        }
    }
    for (project, (hours, costing, billing)) in project_rollup {
        sqlx::query(
            "UPDATE doc_project SET \
                actual_time = GREATEST(0, COALESCE(actual_time, 0) - $3), \
                total_costing_amount = GREATEST(0, COALESCE(total_costing_amount, 0) - $4), \
                total_billable_amount = GREATEST(0, COALESCE(total_billable_amount, 0) - $5), \
                modified = NOW() \
             WHERE name = $1 AND company = $2",
        )
        .bind(&project)
        .bind(company)
        .bind(hours)
        .bind(costing)
        .bind(billing)
        .execute(&mut *conn)
        .await?;
    }
    for (task, (hours, costing, billing)) in task_rollup {
        sqlx::query(
            "UPDATE doc_task SET \
                actual_time = GREATEST(0, COALESCE(actual_time, 0) - $3), \
                total_costing_amount = GREATEST(0, COALESCE(total_costing_amount, 0) - $4), \
                total_billing_amount = GREATEST(0, COALESCE(total_billing_amount, 0) - $5), \
                modified = NOW() \
             WHERE name = $1 AND (company = $2 OR company IS NULL OR company = '')",
        )
        .bind(&task)
        .bind(company)
        .bind(hours)
        .bind(costing)
        .bind(billing)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query("UPDATE doc_timesheet SET status = 'Cancelled', modified = NOW() WHERE name = $1")
        .bind(name)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
