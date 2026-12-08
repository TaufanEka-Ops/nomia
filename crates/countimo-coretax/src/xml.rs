use std::str::FromStr;

use chrono::NaiveDate;
use countimo_types::TaxTransactionCode;
use quick_xml::events::{BytesDecl, BytesStart, BytesText, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use rust_decimal::Decimal;

use crate::error::CoreTaxError;
use crate::types::{
    BuyerDocumentType, CoreTaxBatch, CoreTaxBatchInvoice, CoreTaxBatchLine, CoreTaxSchemaVersion,
    CoreTaxXmlOutput, GoodsServiceOpt, ParsedTaxInvoice, ParsedTaxInvoiceBulk, TaxInvoiceOpt,
};
use crate::validate::validate_batch_impl;

const XSI_NS: &str = "http://www.w3.org/2001/XMLSchema-instance";
const XSD_LOCATION_V1: &str = "TaxInvoice.xsd";

const TAX_INVOICE_TAGS: [&str; 17] = [
    "TaxInvoiceDate",
    "TaxInvoiceOpt",
    "TrxCode",
    "AddInfo",
    "CustomDoc",
    "CustomDocMonthYear",
    "RefDesc",
    "FacilityStamp",
    "SellerIDTKU",
    "BuyerTin",
    "BuyerDocument",
    "BuyerCountry",
    "BuyerDocumentNumber",
    "BuyerName",
    "BuyerAdress",
    "BuyerEmail",
    "BuyerIDTKU",
];

const GOOD_SERVICE_TAGS: [&str; 13] = [
    "Opt",
    "Code",
    "Name",
    "Unit",
    "Price",
    "Qty",
    "TotalDiscount",
    "TaxBase",
    "OtherTaxBase",
    "VATRate",
    "VAT",
    "STLGRate",
    "STLG",
];

fn format_decimal(value: Decimal) -> String {
    let normalized = if value.is_zero() {
        Decimal::ZERO
    } else {
        value.normalize()
    };
    normalized.to_string()
}

/// Returns `true` when `c` is a legal W3C XML 1.0 §2.2 `Char`.
pub(crate) fn is_valid_xml_1_0_char(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}'
    )
}

pub(crate) fn find_invalid_xml_1_0_char(value: &str) -> Option<char> {
    value.chars().find(|&c| !is_valid_xml_1_0_char(c))
}

fn opt_non_empty(value: &Option<String>) -> Option<String> {
    value.as_ref().filter(|s| !s.is_empty()).cloned()
}

fn write_scalar<W: std::io::Write>(
    writer: &mut Writer<W>,
    tag: &str,
    value: &str,
) -> Result<(), CoreTaxError> {
    if let Some(bad) = find_invalid_xml_1_0_char(value) {
        return Err(CoreTaxError::XmlSerialization(format!(
            "karakter XML 1.0 tidak valid (U+{:04X}) pada <{tag}>",
            bad as u32
        )));
    }
    if value.is_empty() {
        writer
            .create_element(tag)
            .write_empty()
            .map(|_| ())
            .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))
    } else {
        writer
            .create_element(tag)
            .write_text_content(BytesText::new(value))
            .map(|_| ())
            .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))
    }
}

fn write_v1_xml(batch: &CoreTaxBatch) -> Result<String, CoreTaxError> {
    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    writer
        .write_event(Event::Decl(BytesDecl::new("1.0", Some("utf-8"), None)))
        .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))?;

    let mut root = BytesStart::new("TaxInvoiceBulk");
    root.push_attribute(("xmlns:xsi", XSI_NS));
    root.push_attribute(("xsi:noNamespaceSchemaLocation", XSD_LOCATION_V1));
    writer
        .write_event(Event::Start(root))
        .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))?;

    write_scalar(&mut writer, "TIN", &batch.seller_tin)?;

    writer
        .create_element("ListOfTaxInvoice")
        .write_inner_content(|w| {
            for inv in &batch.invoices {
                w.create_element("TaxInvoice")
                    .write_inner_content(|iw| {
                        let date_str = inv.tax_invoice_date.format("%Y-%m-%d").to_string();
                        write_scalar_io(iw, "TaxInvoiceDate", &date_str)?;
                        write_scalar_io(iw, "TaxInvoiceOpt", inv.tax_invoice_opt.as_str())?;
                        write_scalar_io(iw, "TrxCode", inv.transaction_code.as_str())?;
                        write_opt_scalar_io(iw, "AddInfo", inv.add_info.as_deref())?;
                        write_opt_scalar_io(iw, "CustomDoc", inv.custom_doc.as_deref())?;
                        write_opt_scalar_io(
                            iw,
                            "CustomDocMonthYear",
                            inv.custom_doc_month_year.as_deref(),
                        )?;
                        write_opt_scalar_io(iw, "RefDesc", inv.ref_desc.as_deref())?;
                        write_opt_scalar_io(iw, "FacilityStamp", inv.facility_stamp.as_deref())?;
                        write_scalar_io(iw, "SellerIDTKU", &inv.seller_idtku)?;
                        write_scalar_io(iw, "BuyerTin", &inv.buyer_tin)?;
                        write_scalar_io(iw, "BuyerDocument", inv.buyer_document.as_str())?;
                        write_scalar_io(iw, "BuyerCountry", &inv.buyer_country)?;
                        write_opt_scalar_io(
                            iw,
                            "BuyerDocumentNumber",
                            inv.buyer_document_number.as_deref(),
                        )?;
                        write_scalar_io(iw, "BuyerName", &inv.buyer_name)?;
                        write_scalar_io(iw, "BuyerAdress", &inv.buyer_address)?;
                        write_opt_scalar_io(iw, "BuyerEmail", inv.buyer_email.as_deref())?;
                        write_opt_scalar_io(iw, "BuyerIDTKU", inv.buyer_idtku.as_deref())?;

                        iw.create_element("ListOfGoodService")
                            .write_inner_content(|gw| {
                                for line in &inv.lines {
                                    gw.create_element("GoodService").write_inner_content(|lw| {
                                        write_scalar_io(lw, "Opt", line.opt.as_str())?;
                                        write_scalar_io(lw, "Code", &line.code)?;
                                        write_scalar_io(lw, "Name", &line.name)?;
                                        write_scalar_io(lw, "Unit", &line.unit_code)?;
                                        write_scalar_io(lw, "Price", &format_decimal(line.price))?;
                                        write_scalar_io(lw, "Qty", &format_decimal(line.qty))?;
                                        write_scalar_io(
                                            lw,
                                            "TotalDiscount",
                                            &format_decimal(line.total_discount),
                                        )?;
                                        write_scalar_io(
                                            lw,
                                            "TaxBase",
                                            &format_decimal(line.tax_base),
                                        )?;
                                        write_scalar_io(
                                            lw,
                                            "OtherTaxBase",
                                            &format_decimal(line.other_tax_base),
                                        )?;
                                        write_scalar_io(
                                            lw,
                                            "VATRate",
                                            &format_decimal(line.vat_rate),
                                        )?;
                                        write_scalar_io(lw, "VAT", &format_decimal(line.vat))?;
                                        write_scalar_io(
                                            lw,
                                            "STLGRate",
                                            &format_decimal(line.stlg_rate),
                                        )?;
                                        write_scalar_io(lw, "STLG", &format_decimal(line.stlg))?;
                                        Ok(())
                                    })?;
                                }
                                Ok(())
                            })?;
                        Ok(())
                    })?;
            }
            Ok(())
        })
        .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))?;

    writer
        .write_event(Event::End(quick_xml::events::BytesEnd::new("TaxInvoiceBulk")))
        .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))?;

    String::from_utf8(writer.into_inner())
        .map_err(|e| CoreTaxError::XmlSerialization(e.to_string()))
}

fn write_scalar_io<W: std::io::Write>(
    writer: &mut Writer<W>,
    tag: &str,
    value: &str,
) -> std::io::Result<()> {
    if let Some(bad) = find_invalid_xml_1_0_char(value) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "karakter XML 1.0 tidak valid (U+{:04X}) pada <{tag}>",
                bad as u32
            ),
        ));
    }
    if value.is_empty() {
        writer.create_element(tag).write_empty()?;
    } else {
        writer
            .create_element(tag)
            .write_text_content(BytesText::new(value))?;
    }
    Ok(())
}

fn write_opt_scalar_io<W: std::io::Write>(
    writer: &mut Writer<W>,
    tag: &str,
    value: Option<&str>,
) -> std::io::Result<()> {
    match value.filter(|s| !s.is_empty()) {
        Some(v) => write_scalar_io(writer, tag, v),
        None => write_scalar_io(writer, tag, ""),
    }
}

fn next_prolog_event<'a>(reader: &mut Reader<&'a [u8]>) -> Result<Event<'a>, CoreTaxError> {
    let mut seen_decl = false;
    loop {
        match reader
            .read_event()
            .map_err(|e| CoreTaxError::XmlParse(e.to_string()))?
        {
            Event::Decl(_) => {
                if seen_decl {
                    return Err(CoreTaxError::XmlParse(
                        "deklarasi XML <?xml ...?> duplikat di prolog dokumen".to_owned(),
                    ));
                }
                seen_decl = true;
            }
            Event::Comment(c) => {
                if let Some(bad) = find_invalid_xml_1_0_char(&c.xml10_content()) {
                    return Err(CoreTaxError::XmlParse(format!(
                        "karakter XML 1.0 tidak valid (U+{:04X}) pada komentar XML",
                        bad as u32
                    )));
                }
            }
            Event::Text(t) => {
                let text = t.xml10_content();
                if let Some(bad) = find_invalid_xml_1_0_char(&text) {
                    return Err(CoreTaxError::XmlParse(format!(
                        "karakter XML 1.0 tidak valid (U+{:04X}) pada prolog XML",
                        bad as u32
                    )));
                }
                if text.trim().is_empty() {
                    continue;
                }
                return Err(CoreTaxError::XmlParse(format!(
                    "teks tak terduga di luar elemen skalar XML: '{}'",
                    text.trim()
                )));
            }
            other => return Ok(other),
        }
    }
}

fn next_structural_event<'a>(reader: &mut Reader<&'a [u8]>) -> Result<Event<'a>, CoreTaxError> {
    loop {
        match reader
            .read_event()
            .map_err(|e| CoreTaxError::XmlParse(e.to_string()))?
        {
            Event::Comment(c) => {
                if let Some(bad) = find_invalid_xml_1_0_char(&c.xml10_content()) {
                    return Err(CoreTaxError::XmlParse(format!(
                        "karakter XML 1.0 tidak valid (U+{:04X}) pada komentar XML",
                        bad as u32
                    )));
                }
            }
            Event::Text(t) => {
                let text = t.xml10_content();
                if let Some(bad) = find_invalid_xml_1_0_char(&text) {
                    return Err(CoreTaxError::XmlParse(format!(
                        "karakter XML 1.0 tidak valid (U+{:04X}) di luar elemen skalar XML",
                        bad as u32
                    )));
                }
                if text.trim().is_empty() {
                    continue;
                }
                return Err(CoreTaxError::XmlParse(format!(
                    "teks tak terduga di luar elemen skalar XML: '{}'",
                    text.trim()
                )));
            }
            other => return Ok(other),
        }
    }
}

fn reject_any_attributes(tag: &str, start: &BytesStart<'_>) -> Result<(), CoreTaxError> {
    if let Some(attr_res) = start.attributes().next() {
        let attr = attr_res.map_err(|e| CoreTaxError::XmlParse(e.to_string()))?;
        let key = attr.key.into_inner();
        return Err(CoreTaxError::XmlParse(format!(
            "atribut tak terduga '{key}' pada elemen <{tag}>"
        )));
    }
    Ok(())
}

fn read_scalar_body(
    reader: &mut Reader<&[u8]>,
    expected_tag: &str,
    is_empty: bool,
) -> Result<String, CoreTaxError> {
    if is_empty {
        return Ok(String::new());
    }

    let mut out = String::new();
    loop {
        match reader
            .read_event()
            .map_err(|e| CoreTaxError::XmlParse(e.to_string()))?
        {
            Event::Text(t) => {
                let text = t.xml10_content();
                if let Some(bad) = find_invalid_xml_1_0_char(&text) {
                    return Err(CoreTaxError::XmlParse(format!(
                        "karakter XML 1.0 tidak valid (U+{:04X}) pada <{expected_tag}>",
                        bad as u32
                    )));
                }
                out.push_str(&text);
            }
            Event::GeneralRef(r) => match r.as_ref() {
                "amp" => out.push('&'),
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "apos" => out.push('\''),
                "quot" => out.push('"'),
                other => {
                    let ch = r.resolve_char_ref().map_err(|e| {
                        CoreTaxError::XmlParse(format!(
                            "referensi karakter XML tidak valid '&{other};': {e}"
                        ))
                    })?;
                    match ch {
                        Some(c) => {
                            if !is_valid_xml_1_0_char(c) {
                                return Err(CoreTaxError::XmlParse(format!(
                                    "referensi karakter XML 1.0 tidak diizinkan '&{other};' (U+{:04X}) pada <{expected_tag}>",
                                    c as u32
                                )));
                            }
                            out.push(c);
                        }
                        None => {
                            return Err(CoreTaxError::XmlParse(format!(
                                "referensi entitas XML tidak dikenal '&{other};' pada <{expected_tag}>"
                            )));
                        }
                    }
                }
            },
            Event::End(end) => {
                let end_name = end.name().into_inner();
                if end_name != expected_tag {
                    return Err(CoreTaxError::XmlParse(format!(
                        "tag penutup tidak cocok: diharapkan </{expected_tag}>, ditemukan </{end_name}>"
                    )));
                }
                return Ok(out);
            }
            Event::Start(s) | Event::Empty(s) => {
                let nested = s.name().into_inner();
                return Err(CoreTaxError::XmlParse(format!(
                    "elemen bersarang tak terduga <{nested}> di dalam elemen skalar <{expected_tag}>"
                )));
            }
            Event::Eof => {
                return Err(CoreTaxError::XmlParse(format!(
                    "akhir dokumen tak terduga sebelum </{expected_tag}>"
                )));
            }
            other => {
                return Err(CoreTaxError::XmlParse(format!(
                    "event XML tidak diizinkan di dalam <{expected_tag}>: {other:?}"
                )));
            }
        }
    }
}

fn read_expected_scalar(
    reader: &mut Reader<&[u8]>,
    expected_tag: &str,
) -> Result<String, CoreTaxError> {
    match next_structural_event(reader)? {
        Event::Start(s) => {
            let name = s.name().into_inner();
            if name != expected_tag {
                return Err(CoreTaxError::XmlParse(format!(
                    "urutan elemen XSD salah: diharapkan <{expected_tag}>, ditemukan <{name}>"
                )));
            }
            reject_any_attributes(expected_tag, &s)?;
            read_scalar_body(reader, expected_tag, false)
        }
        Event::Empty(s) => {
            let name = s.name().into_inner();
            if name != expected_tag {
                return Err(CoreTaxError::XmlParse(format!(
                    "urutan elemen XSD salah: diharapkan <{expected_tag}>, ditemukan <{name}/>"
                )));
            }
            reject_any_attributes(expected_tag, &s)?;
            read_scalar_body(reader, expected_tag, true)
        }
        Event::End(e) => {
            let name = e.name().into_inner();
            Err(CoreTaxError::XmlParse(format!(
                "elemen wajib <{expected_tag}> hilang sebelum </{name}>"
            )))
        }
        other => Err(CoreTaxError::XmlParse(format!(
            "diharapkan elemen <{expected_tag}>, ditemukan {other:?}"
        ))),
    }
}

fn expect_open_tag(reader: &mut Reader<&[u8]>, expected_tag: &str) -> Result<(), CoreTaxError> {
    match next_structural_event(reader)? {
        Event::Start(s) => {
            let name = s.name().into_inner();
            if name != expected_tag {
                return Err(CoreTaxError::XmlParse(format!(
                    "diharapkan <{expected_tag}>, ditemukan <{name}>"
                )));
            }
            reject_any_attributes(expected_tag, &s)?;
            Ok(())
        }
        other => Err(CoreTaxError::XmlParse(format!(
            "diharapkan <{expected_tag}>, ditemukan {other:?}"
        ))),
    }
}

fn expect_close_tag(
    reader: &mut Reader<&[u8]>,
    expected_tag: &str,
) -> Result<(), CoreTaxError> {
    match next_structural_event(reader)? {
        Event::End(e) => {
            let name = e.name().into_inner();
            if name != expected_tag {
                return Err(CoreTaxError::XmlParse(format!(
                    "diharapkan </{expected_tag}>, ditemukan </{name}>"
                )));
            }
            Ok(())
        }
        other => Err(CoreTaxError::XmlParse(format!(
            "diharapkan </{expected_tag}>, ditemukan {other:?}"
        ))),
    }
}

fn is_strict_unsigned_xsd_decimal(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    match s.split_once('.') {
        Some((int_part, frac_part)) => {
            !int_part.is_empty()
                && !frac_part.is_empty()
                && int_part.bytes().all(|b| b.is_ascii_digit())
                && frac_part.bytes().all(|b| b.is_ascii_digit())
        }
        None => s.bytes().all(|b| b.is_ascii_digit()),
    }
}

fn parse_decimal_field(field: &str, raw: &str) -> Result<Decimal, CoreTaxError> {
    if !is_strict_unsigned_xsd_decimal(raw) {
        return Err(CoreTaxError::XmlParse(format!(
            "nilai desimal <{field}> harus berformat xs:decimal non-negatif ketat tanpa spasi/eksponen/pemisah ('{raw}')"
        )));
    }
    Decimal::from_str(raw).map_err(|e| {
        CoreTaxError::XmlParse(format!(
            "nilai desimal <{field}> tidak valid ('{raw}'): {e}"
        ))
    })
}

fn reject_whitespace_padding(field: &str, raw: &str) -> Result<(), CoreTaxError> {
    if raw.trim() != raw {
        return Err(CoreTaxError::XmlParse(format!(
            "nilai <{field}> tidak boleh memiliki spasi di awal atau akhir ('{raw}')"
        )));
    }
    Ok(())
}

fn parse_strict_iso_date(raw: &str) -> Result<NaiveDate, CoreTaxError> {
    let bytes = raw.as_bytes();
    let valid_shape = bytes.len() == 10
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit);
    if !valid_shape {
        return Err(CoreTaxError::XmlParse(format!(
            "tanggal <TaxInvoiceDate> harus berformat ketat YYYY-MM-DD (diterima: '{raw}')"
        )));
    }
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|e| {
        CoreTaxError::XmlParse(format!(
            "tanggal <TaxInvoiceDate> tidak valid ('{raw}'): {e}"
        ))
    })
}

fn parse_good_service(reader: &mut Reader<&[u8]>) -> Result<CoreTaxBatchLine, CoreTaxError> {
    let mut vals: [String; 13] = Default::default();
    for (idx, tag) in GOOD_SERVICE_TAGS.iter().enumerate() {
        vals[idx] = read_expected_scalar(reader, tag)?;
    }
    expect_close_tag(reader, "GoodService")?;

    reject_whitespace_padding("Opt", &vals[0])?;
    let opt = GoodsServiceOpt::from_str(&vals[0])?;
    let code = vals[1].clone();
    let name = vals[2].clone();
    let unit_code = vals[3].clone();
    let price = parse_decimal_field("Price", &vals[4])?;
    let qty = parse_decimal_field("Qty", &vals[5])?;
    let total_discount = parse_decimal_field("TotalDiscount", &vals[6])?;
    let tax_base = parse_decimal_field("TaxBase", &vals[7])?;
    let other_tax_base = parse_decimal_field("OtherTaxBase", &vals[8])?;
    let vat_rate = parse_decimal_field("VATRate", &vals[9])?;
    let vat = parse_decimal_field("VAT", &vals[10])?;
    let stlg_rate = parse_decimal_field("STLGRate", &vals[11])?;
    let stlg = parse_decimal_field("STLG", &vals[12])?;

    Ok(CoreTaxBatchLine {
        opt,
        code,
        name,
        unit_code,
        price,
        qty,
        total_discount,
        tax_base,
        other_tax_base,
        vat_rate,
        vat,
        stlg_rate,
        stlg,
    })
}

fn parse_tax_invoice(reader: &mut Reader<&[u8]>) -> Result<ParsedTaxInvoice, CoreTaxError> {
    let mut vals: [String; 17] = Default::default();
    for (idx, tag) in TAX_INVOICE_TAGS.iter().enumerate() {
        vals[idx] = read_expected_scalar(reader, tag)?;
    }

    expect_open_tag(reader, "ListOfGoodService")?;
    let mut lines = Vec::new();
    loop {
        match next_structural_event(reader)? {
            Event::Start(s) => {
                let name = s.name().into_inner();
                if name != "GoodService" {
                    return Err(CoreTaxError::XmlParse(format!(
                        "diharapkan <GoodService> di dalam <ListOfGoodService>, ditemukan <{name}>"
                    )));
                }
                reject_any_attributes("GoodService", &s)?;
                lines.push(parse_good_service(reader)?);
            }
            Event::End(e) => {
                let name = e.name().into_inner();
                if name != "ListOfGoodService" {
                    return Err(CoreTaxError::XmlParse(format!(
                        "tag penutup tidak cocok: diharapkan </ListOfGoodService>, ditemukan </{name}>"
                    )));
                }
                break;
            }
            other => {
                return Err(CoreTaxError::XmlParse(format!(
                    "event tak terduga di dalam <ListOfGoodService>: {other:?}"
                )));
            }
        }
    }

    if lines.is_empty() {
        return Err(CoreTaxError::XmlParse(
            "<ListOfGoodService> wajib berisi minimal satu <GoodService>".to_owned(),
        ));
    }

    expect_close_tag(reader, "TaxInvoice")?;

    let tax_invoice_date = parse_strict_iso_date(&vals[0])?;
    reject_whitespace_padding("TaxInvoiceOpt", &vals[1])?;
    let tax_invoice_opt = TaxInvoiceOpt::from_str(&vals[1])?;
    reject_whitespace_padding("TrxCode", &vals[2])?;
    let transaction_code = TaxTransactionCode::from_str(&vals[2])
        .map_err(|e| CoreTaxError::XmlParse(e.to_string()))?;
    reject_whitespace_padding("BuyerDocument", &vals[10])?;
    let buyer_document = BuyerDocumentType::from_str(&vals[10])?;

    let opt_str = |s: &str| if s.is_empty() { None } else { Some(s.to_owned()) };

    Ok(ParsedTaxInvoice {
        tax_invoice_date,
        tax_invoice_opt,
        transaction_code,
        add_info: opt_str(&vals[3]),
        custom_doc: opt_str(&vals[4]),
        custom_doc_month_year: opt_str(&vals[5]),
        ref_desc: opt_str(&vals[6]),
        facility_stamp: opt_str(&vals[7]),
        seller_idtku: vals[8].clone(),
        buyer_tin: vals[9].clone(),
        buyer_document,
        buyer_country: vals[11].clone(),
        buyer_document_number: opt_str(&vals[12]),
        buyer_name: vals[13].clone(),
        buyer_address: vals[14].clone(),
        buyer_email: opt_str(&vals[15]),
        buyer_idtku: opt_str(&vals[16]),
        lines,
    })
}

pub(crate) fn parse_v1_xml(xml: &str) -> Result<ParsedTaxInvoiceBulk, CoreTaxError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    match next_prolog_event(&mut reader)? {
        Event::Start(s) => {
            let name = s.name().into_inner();
            if name != "TaxInvoiceBulk" {
                return Err(CoreTaxError::XmlParse(format!(
                    "elemen akar XML harus <TaxInvoiceBulk>, ditemukan <{name}>"
                )));
            }
            let mut found_xmlns_xsi = false;
            let mut found_schema_loc = false;
            for attr_res in s.attributes() {
                let attr = attr_res.map_err(|e| CoreTaxError::XmlParse(e.to_string()))?;
                let key = attr.key.into_inner();
                let val = attr
                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                    .map_err(|e| CoreTaxError::XmlParse(e.to_string()))?;
                match key {
                    "xmlns:xsi" => {
                        if found_xmlns_xsi {
                            return Err(CoreTaxError::XmlParse(
                                "atribut duplikat xmlns:xsi pada <TaxInvoiceBulk>".to_owned(),
                            ));
                        }
                        if val != XSI_NS {
                            return Err(CoreTaxError::XmlParse(format!(
                                "nilai xmlns:xsi harus '{XSI_NS}', ditemukan '{val}'"
                            )));
                        }
                        found_xmlns_xsi = true;
                    }
                    "xsi:noNamespaceSchemaLocation" => {
                        if found_schema_loc {
                            return Err(CoreTaxError::XmlParse(
                                "atribut duplikat xsi:noNamespaceSchemaLocation pada <TaxInvoiceBulk>"
                                    .to_owned(),
                            ));
                        }
                        if val != XSD_LOCATION_V1 {
                            return Err(CoreTaxError::XmlParse(format!(
                                "nilai xsi:noNamespaceSchemaLocation harus '{XSD_LOCATION_V1}', ditemukan '{val}'"
                            )));
                        }
                        found_schema_loc = true;
                    }
                    other => {
                        return Err(CoreTaxError::XmlParse(format!(
                            "atribut tak terduga '{other}' pada <TaxInvoiceBulk>"
                        )));
                    }
                }
            }
            if !found_xmlns_xsi {
                return Err(CoreTaxError::XmlParse(
                    "atribut wajib xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" tidak ditemukan pada <TaxInvoiceBulk>"
                        .to_owned(),
                ));
            }
            if !found_schema_loc {
                return Err(CoreTaxError::XmlParse(
                    "atribut wajib xsi:noNamespaceSchemaLocation=\"TaxInvoice.xsd\" tidak ditemukan pada <TaxInvoiceBulk>"
                        .to_owned(),
                ));
            }
        }
        other => {
            return Err(CoreTaxError::XmlParse(format!(
                "elemen akar XML <TaxInvoiceBulk> tidak ditemukan: {other:?}"
            )));
        }
    }

    let seller_tin = read_expected_scalar(&mut reader, "TIN")?;
    expect_open_tag(&mut reader, "ListOfTaxInvoice")?;

    let mut invoices = Vec::new();
    loop {
        match next_structural_event(&mut reader)? {
            Event::Start(s) => {
                let name = s.name().into_inner();
                if name != "TaxInvoice" {
                    return Err(CoreTaxError::XmlParse(format!(
                        "diharapkan <TaxInvoice> di dalam <ListOfTaxInvoice>, ditemukan <{name}>"
                    )));
                }
                reject_any_attributes("TaxInvoice", &s)?;
                invoices.push(parse_tax_invoice(&mut reader)?);
            }
            Event::End(e) => {
                let name = e.name().into_inner();
                if name != "ListOfTaxInvoice" {
                    return Err(CoreTaxError::XmlParse(format!(
                        "tag penutup tidak cocok: diharapkan </ListOfTaxInvoice>, ditemukan </{name}>"
                    )));
                }
                break;
            }
            other => {
                return Err(CoreTaxError::XmlParse(format!(
                    "event tak terduga di dalam <ListOfTaxInvoice>: {other:?}"
                )));
            }
        }
    }

    if invoices.is_empty() {
        return Err(CoreTaxError::XmlParse(
            "<ListOfTaxInvoice> wajib berisi minimal satu <TaxInvoice>".to_owned(),
        ));
    }

    expect_close_tag(&mut reader, "TaxInvoiceBulk")?;

    match next_structural_event(&mut reader)? {
        Event::Eof => {}
        other => {
            return Err(CoreTaxError::XmlParse(format!(
                "konten tak terduga setelah </TaxInvoiceBulk>: {other:?}"
            )));
        }
    }

    Ok(ParsedTaxInvoiceBulk {
        schema_version: CoreTaxSchemaVersion::V1,
        seller_tin,
        invoices,
    })
}

fn verify_round_trip(
    batch: &CoreTaxBatch,
    parsed: &ParsedTaxInvoiceBulk,
) -> Result<(), CoreTaxError> {
    if parsed.seller_tin != batch.seller_tin {
        return Err(CoreTaxError::XmlRoundTripMismatch(format!(
            "TIN penjual tidak cocok: diharapkan '{}', hasil parse '{}'",
            batch.seller_tin, parsed.seller_tin
        )));
    }
    if parsed.invoices.len() != batch.invoices.len() {
        return Err(CoreTaxError::XmlRoundTripMismatch(format!(
            "jumlah faktur tidak cocok: diharapkan {}, hasil parse {}",
            batch.invoices.len(),
            parsed.invoices.len()
        )));
    }

    for (idx, (orig, round)) in batch.invoices.iter().zip(parsed.invoices.iter()).enumerate() {
        if !invoice_round_trip_matches(orig, round) {
            return Err(CoreTaxError::XmlRoundTripMismatch(format!(
                "data faktur ke-{} ('{}') tidak identik setelah round-trip XML",
                idx + 1,
                orig.invoice_id
            )));
        }
    }

    Ok(())
}

fn invoice_round_trip_matches(orig: &CoreTaxBatchInvoice, round: &ParsedTaxInvoice) -> bool {
    if orig.tax_invoice_date != round.tax_invoice_date
        || orig.tax_invoice_opt != round.tax_invoice_opt
        || orig.transaction_code != round.transaction_code
        || opt_non_empty(&orig.add_info) != round.add_info
        || opt_non_empty(&orig.custom_doc) != round.custom_doc
        || opt_non_empty(&orig.custom_doc_month_year) != round.custom_doc_month_year
        || opt_non_empty(&orig.ref_desc) != round.ref_desc
        || opt_non_empty(&orig.facility_stamp) != round.facility_stamp
        || orig.seller_idtku != round.seller_idtku
        || orig.buyer_tin != round.buyer_tin
        || orig.buyer_document != round.buyer_document
        || orig.buyer_country != round.buyer_country
        || opt_non_empty(&orig.buyer_document_number) != round.buyer_document_number
        || orig.buyer_name != round.buyer_name
        || orig.buyer_address != round.buyer_address
        || opt_non_empty(&orig.buyer_email) != round.buyer_email
        || opt_non_empty(&orig.buyer_idtku) != round.buyer_idtku
        || orig.lines.len() != round.lines.len()
    {
        return false;
    }

    let mut sum_tax_base = Decimal::ZERO;
    let mut sum_other_tax_base = Decimal::ZERO;
    let mut sum_vat = Decimal::ZERO;
    let mut sum_stlg = Decimal::ZERO;

    for (a, b) in orig.lines.iter().zip(round.lines.iter()) {
        if a.opt != b.opt
            || a.code != b.code
            || a.name != b.name
            || a.unit_code != b.unit_code
            || a.price != b.price
            || a.qty != b.qty
            || a.total_discount != b.total_discount
            || a.tax_base != b.tax_base
            || a.other_tax_base != b.other_tax_base
            || a.vat_rate != b.vat_rate
            || a.vat != b.vat
            || a.stlg_rate != b.stlg_rate
            || a.stlg != b.stlg
        {
            return false;
        }
        let Some(next_tax_base) = sum_tax_base.checked_add(b.tax_base) else {
            return false;
        };
        let Some(next_other_tax_base) = sum_other_tax_base.checked_add(b.other_tax_base) else {
            return false;
        };
        let Some(next_vat) = sum_vat.checked_add(b.vat) else {
            return false;
        };
        let Some(next_stlg) = sum_stlg.checked_add(b.stlg) else {
            return false;
        };
        sum_tax_base = next_tax_base;
        sum_other_tax_base = next_other_tax_base;
        sum_vat = next_vat;
        sum_stlg = next_stlg;
    }

    sum_tax_base == orig.total_tax_base
        && sum_other_tax_base == orig.total_other_tax_base
        && sum_vat == orig.total_vat_amount
        && sum_stlg == orig.total_stlg_amount
}

pub(crate) fn export_xml_impl(
    batch: &CoreTaxBatch,
    version: CoreTaxSchemaVersion,
) -> Result<CoreTaxXmlOutput, CoreTaxError> {
    let summary = validate_batch_impl(batch)?;

    match version {
        CoreTaxSchemaVersion::V1 => {
            let xml = write_v1_xml(batch)?;
            let parsed = parse_v1_xml(&xml)?;
            verify_round_trip(batch, &parsed)?;

            Ok(CoreTaxXmlOutput {
                schema_version: version,
                xml,
                invoice_count: summary.invoice_count,
                total_tax_base: summary.total_tax_base,
                total_other_tax_base: summary.total_other_tax_base,
                total_vat: summary.total_vat_amount,
                total_stlg: summary.total_stlg_amount,
            })
        }
    }
}

pub(crate) fn parse_xml_impl(
    xml: &str,
    version: CoreTaxSchemaVersion,
) -> Result<ParsedTaxInvoiceBulk, CoreTaxError> {
    match version {
        CoreTaxSchemaVersion::V1 => parse_v1_xml(xml),
    }
}
