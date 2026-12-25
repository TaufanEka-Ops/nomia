use chrono::{DateTime, Utc};
use countimo_metadata::{AutonameMode, DoctypeSpec};
use serde_json::{Map, Value};
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

use crate::error::ServerError;

async fn next_series_counter(
    tx: &mut Transaction<'_, Postgres>,
    series_key: &str,
) -> Result<i64, ServerError> {
    let row = sqlx::query(
        r#"
        INSERT INTO "sys_series" ("name", "current", "updated_at")
        VALUES ($1, 1, NOW())
        ON CONFLICT ("name") DO UPDATE
            SET "current" = "sys_series"."current" + 1,
                "updated_at" = NOW()
        RETURNING "current"
        "#,
    )
    .bind(series_key)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.get("current"))
}

fn is_series_token(seg: &str) -> bool {
    matches!(seg, "YYYY" | "YY" | "MM" | "DD") || (!seg.is_empty() && seg.chars().all(|c| c == '#'))
}

/// Roman numeral for a calendar month (1..=12), used by `{ROMAN_MM}` document numbering tokens.
pub fn format_roman_month(month: u32) -> &'static str {
    match month {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        9 => "IX",
        10 => "X",
        11 => "XI",
        12 => "XII",
        _ => "",
    }
}

fn is_hash_token(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c == '#')
}

fn expand_blueprint_pattern_at(pattern: &str, counter: i64, now: DateTime<Utc>) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut rest = pattern;
    let mut has_hash_token = false;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let key = after_open[..close].trim();
            if is_hash_token(key) {
                has_hash_token = true;
                out.push_str(&format!("{counter:0width$}", width = key.len()));
            } else {
                match key {
                    "YYYY" => out.push_str(&now.format("%Y").to_string()),
                    "YY" => out.push_str(&now.format("%y").to_string()),
                    "MM" => out.push_str(&now.format("%m").to_string()),
                    "DD" => out.push_str(&now.format("%d").to_string()),
                    "ROMAN_MM" => {
                        let month = now.format("%m").to_string().parse::<u32>().unwrap_or(1);
                        out.push_str(format_roman_month(month));
                    }
                    _ => {
                        out.push('{');
                        out.push_str(&after_open[..close]);
                        out.push('}');
                    }
                }
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    if !has_hash_token {
        out.push_str(&format!("{counter:05}"));
    }
    out
}

/// Expands both the friendly Indonesian `{YYYY}/{MM}/{ROMAN_MM}/{####}` syntax and the
/// legacy ERPNext dot-delimited series syntax (`ACC-SINV-.YYYY.-.#####`).
pub fn preview_numbering_pattern(pattern: &str, counter: i64, now: DateTime<Utc>) -> String {
    if pattern.contains('{') {
        expand_blueprint_pattern_at(pattern, counter, now)
    } else {
        expand_series_pattern_at(pattern, counter, now)
    }
}

fn fnv1a_hex(text: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn legacy_series_key_at(pattern: &str, now: DateTime<Utc>) -> String {
    let parts: Vec<&str> = pattern.split('.').collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    for (idx, &part) in parts.iter().enumerate() {
        let cur_is_token = is_series_token(part);
        if idx > 0 {
            let prev_is_token = is_series_token(parts[idx - 1]);
            if !prev_is_token && !cur_is_token {
                out.push('.');
            }
        }
        match part {
            "YYYY" => out.push_str(&now.format("%Y").to_string()),
            "YY" => out.push_str(&now.format("%y").to_string()),
            "MM" => out.push_str(&now.format("%m").to_string()),
            "DD" => out.push_str(&now.format("%d").to_string()),
            other => out.push_str(other),
        }
    }
    out
}

fn blueprint_period_key(pattern: &str, now: DateTime<Utc>) -> String {
    if !pattern.contains('{') {
        return legacy_series_key_at(pattern, now);
    }
    let mut out = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let key = after_open[..close].trim();
            if is_hash_token(key) {
                // Counter placeholder does not belong to the reset-period key.
            } else {
                match key {
                    "YYYY" => out.push_str(&now.format("%Y").to_string()),
                    "YY" => out.push_str(&now.format("%y").to_string()),
                    "MM" => out.push_str(&now.format("%m").to_string()),
                    "DD" => out.push_str(&now.format("%d").to_string()),
                    "ROMAN_MM" => {
                        let month = now.format("%m").to_string().parse::<u32>().unwrap_or(1);
                        out.push_str(format_roman_month(month));
                    }
                    _ => out.push_str(&after_open[..close]),
                }
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn custom_pattern_series_key(
    company: &str,
    slug: &str,
    pattern: &str,
    now: DateTime<Utc>,
) -> String {
    let period = blueprint_period_key(pattern, now);
    let raw = format!("bp:{company}:{slug}:{pattern}:{period}");
    if raw.chars().count() <= 140 {
        raw
    } else {
        format!("bp:{slug}:{}", fnv1a_hex(&raw))
    }
}

fn validate_manual_doc_no(raw: &str) -> Result<String, ServerError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        return Err(ServerError::Validation(
            "nomor dokumen manual harus 1..120 karakter".to_owned(),
        ));
    }
    if trimmed
        .chars()
        .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/' | '.' | ' ')))
    {
        return Err(ServerError::Validation(
            "nomor dokumen manual mengandung karakter yang tidak diizinkan".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

async fn lookup_blueprint_numbering_rule(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
) -> Result<Option<(String, Value)>, ServerError> {
    let company = payload
        .get("company")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let row = if let Some(company) = company {
        sqlx::query(
            "SELECT \"company\", \"numbering_rules_json\" FROM \"sys_company_blueprint\" WHERE \"company\" = $1 LIMIT 1",
        )
        .bind(company)
        .fetch_optional(&mut **tx)
        .await?
    } else {
        sqlx::query(
            "SELECT \"company\", \"numbering_rules_json\" FROM \"sys_company_blueprint\" ORDER BY \"updated_at\" DESC, \"company\" ASC LIMIT 1",
        )
        .fetch_optional(&mut **tx)
        .await?
    };
    let Some(row) = row else {
        return Ok(None);
    };
    let company: String = row.try_get("company").unwrap_or_default();
    let rules: Value = row.try_get("numbering_rules_json").unwrap_or(Value::Null);
    Ok(rules
        .get(&spec.slug)
        .filter(|rule| rule.is_object())
        .cloned()
        .map(|rule| (company, rule)))
}

fn expand_series_pattern(pattern: &str, counter: i64) -> String {
    expand_series_pattern_at(pattern, counter, Utc::now())
}

fn expand_series_pattern_at(pattern: &str, counter: i64, now: DateTime<Utc>) -> String {
    let parts: Vec<&str> = pattern.split('.').collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut has_hash_token = false;

    for (idx, &part) in parts.iter().enumerate() {
        let cur_is_token = is_series_token(part);
        if idx > 0 {
            let prev_is_token = is_series_token(parts[idx - 1]);
            if !prev_is_token && !cur_is_token {
                out.push('.');
            }
        }
        match part {
            "YYYY" => out.push_str(&now.format("%Y").to_string()),
            "YY" => out.push_str(&now.format("%y").to_string()),
            "MM" => out.push_str(&now.format("%m").to_string()),
            "DD" => out.push_str(&now.format("%d").to_string()),
            seg if !seg.is_empty() && seg.chars().all(|c| c == '#') => {
                has_hash_token = true;
                let width = seg.len();
                out.push_str(&format!("{counter:0width$}"));
            }
            literal => out.push_str(literal),
        }
    }

    if !has_hash_token {
        out.push_str(&format!("{counter:05}"));
    }
    out
}

fn series_key_for_counter(pattern: &str) -> String {
    let now = Utc::now();
    let parts: Vec<&str> = pattern.split('.').collect();
    let mut out = String::with_capacity(pattern.len() + 8);
    for (idx, &part) in parts.iter().enumerate() {
        let cur_is_token = is_series_token(part);
        if idx > 0 {
            let prev_is_token = is_series_token(parts[idx - 1]);
            if !prev_is_token && !cur_is_token {
                out.push('.');
            }
        }
        match part {
            "YYYY" => out.push_str(&now.format("%Y").to_string()),
            "YY" => out.push_str(&now.format("%y").to_string()),
            "MM" => out.push_str(&now.format("%m").to_string()),
            "DD" => out.push_str(&now.format("%d").to_string()),
            other => out.push_str(other),
        }
    }
    out
}

fn render_format_pattern_with_counter(
    pattern: &str,
    payload: &Map<String, Value>,
    counter: Option<i64>,
    now: DateTime<Utc>,
) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let key = after_open[..close].trim();
            if !key.is_empty() && key.chars().all(|c| c == '#') {
                if let Some(counter) = counter {
                    out.push_str(&format!("{counter:0width$}", width = key.len()));
                }
            } else {
                match key {
                    "YYYY" => out.push_str(&now.format("%Y").to_string()),
                    "YY" => out.push_str(&now.format("%y").to_string()),
                    "MM" => out.push_str(&now.format("%m").to_string()),
                    "DD" => out.push_str(&now.format("%d").to_string()),
                    _ => {
                        if let Some(val) = payload.get(key) {
                            match val {
                                Value::String(s) => out.push_str(s.trim()),
                                Value::Number(n) => out.push_str(&n.to_string()),
                                _ => {}
                            }
                        }
                    }
                }
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn format_series_key(pattern: &str, payload: &Map<String, Value>, now: DateTime<Utc>) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let key = after_open[..close].trim();
            if !key.is_empty() && key.chars().all(|c| c == '#') {
                // Counter placeholder does not belong to the series key.
            } else {
                match key {
                    "YYYY" => out.push_str(&now.format("%Y").to_string()),
                    "YY" => out.push_str(&now.format("%y").to_string()),
                    "MM" => out.push_str(&now.format("%m").to_string()),
                    "DD" => out.push_str(&now.format("%d").to_string()),
                    _ => {
                        if let Some(val) = payload.get(key) {
                            match val {
                                Value::String(s) => out.push_str(s.trim()),
                                Value::Number(n) => out.push_str(&n.to_string()),
                                _ => {}
                            }
                        }
                    }
                }
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

fn expand_format_pattern(pattern: &str, payload: &Map<String, Value>) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let key = after_open[..close].trim();
            if let Some(val) = payload.get(key) {
                match val {
                    Value::String(s) => out.push_str(s.trim()),
                    Value::Number(n) => out.push_str(&n.to_string()),
                    _ => {}
                }
            }
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

pub async fn generate_doc_name(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
) -> Result<String, ServerError> {
    if let Some(explicit) = payload
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && spec.autoname.mode != AutonameMode::NamingSeries
    {
        return Ok(explicit.to_owned());
    }

    match spec.autoname.mode {
        AutonameMode::NamingSeries => {
            if let Some((blueprint_company, rule)) =
                lookup_blueprint_numbering_rule(tx, spec, payload).await?
            {
                let allow_manual = rule
                    .get("allow_manual")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if allow_manual
                    && let Some(manual) = payload
                        .get("name")
                        .or_else(|| payload.get("manual_doc_no"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                {
                    let validated = validate_manual_doc_no(manual)?;
                    let check_sql = format!(
                        "SELECT EXISTS(SELECT 1 FROM \"doc_{}\" WHERE \"name\" = $1)",
                        spec.slug
                    );
                    if sqlx::query_scalar::<_, bool>(&check_sql)
                        .bind(&validated)
                        .fetch_one(&mut **tx)
                        .await?
                    {
                        return Err(ServerError::Conflict(format!(
                            "nomor dokumen '{}' sudah digunakan pada {}",
                            validated, spec.label_id
                        )));
                    }
                    return Ok(validated);
                }
                if let Some(pattern) = rule
                    .get("pattern")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let now = Utc::now();
                    let company_key = payload
                        .get("company")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(blueprint_company.as_str());
                    let key = custom_pattern_series_key(company_key, &spec.slug, pattern, now);
                    let mut counter = next_series_counter(tx, &key).await?;
                    let mut candidate = preview_numbering_pattern(pattern, counter, now);
                    let check_sql = format!(
                        "SELECT EXISTS(SELECT 1 FROM \"doc_{}\" WHERE \"name\" = $1)",
                        spec.slug
                    );
                    let mut attempts = 0usize;
                    while sqlx::query_scalar::<_, bool>(&check_sql)
                        .bind(&candidate)
                        .fetch_one(&mut **tx)
                        .await?
                    {
                        attempts += 1;
                        if attempts > 10_000 {
                            return Err(ServerError::Conflict(format!(
                                "tidak dapat menemukan nomor unik untuk pola penomoran '{}'",
                                spec.label_id
                            )));
                        }
                        counter = next_series_counter(tx, &key).await?;
                        candidate = preview_numbering_pattern(pattern, counter, now);
                    }
                    return Ok(candidate);
                }
            }
            let pattern = payload
                .get("naming_series")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .or_else(|| spec.autoname.pattern.clone())
                .unwrap_or_else(|| format!("{}-.YYYY.-.#####", spec.slug.to_uppercase()));
            let key = series_key_for_counter(&pattern);
            let counter = next_series_counter(tx, &key).await?;
            Ok(expand_series_pattern(&pattern, counter))
        }
        AutonameMode::Field => {
            let field = spec.autoname.field.as_deref().ok_or_else(|| {
                ServerError::Internal(format!("autoname.field kosong pada {}", spec.slug))
            })?;
            let val = payload
                .get(field)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    ServerError::Validation(format!(
                        "kolom '{field}' wajib diisi untuk penamaan otomatis {}",
                        spec.label_id
                    ))
                })?;
            Ok(val.to_owned())
        }
        AutonameMode::Format => {
            let pattern = spec.autoname.pattern.as_deref().unwrap_or("");
            if pattern.contains('#') {
                let now = Utc::now();
                let key = format_series_key(pattern, payload, now);
                let counter = next_series_counter(tx, &key).await?;
                Ok(render_format_pattern_with_counter(
                    pattern,
                    payload,
                    Some(counter),
                    now,
                ))
            } else {
                let formatted = expand_format_pattern(pattern, payload);
                if formatted.trim().is_empty() {
                    Ok(Uuid::new_v4().simple().to_string()[..12].to_owned())
                } else {
                    Ok(formatted)
                }
            }
        }
        AutonameMode::Expression => {
            let pattern = spec.autoname.pattern.as_deref().unwrap_or("");
            if pattern.contains('#') {
                let key = series_key_for_counter(pattern);
                let counter = next_series_counter(tx, &key).await?;
                Ok(expand_series_pattern(pattern, counter))
            } else if pattern.contains('{') {
                let formatted = expand_format_pattern(pattern, payload);
                if formatted.trim().is_empty() {
                    Ok(Uuid::new_v4().simple().to_string()[..12].to_owned())
                } else {
                    Ok(formatted)
                }
            } else {
                Ok(Uuid::new_v4().simple().to_string()[..12].to_owned())
            }
        }
        AutonameMode::Autoincrement => {
            let counter = next_series_counter(tx, &spec.slug).await?;
            Ok(counter.to_string())
        }
        AutonameMode::Prompt => payload
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                ServerError::Validation(format!(
                    "kolom 'name' wajib diisi manual untuk {}",
                    spec.label_id
                ))
            }),
        AutonameMode::Hash | AutonameMode::None => {
            Ok(Uuid::new_v4().simple().to_string()[..12].to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn expand_series_pattern_strips_token_delimiters_around_date_and_counter_tokens() {
        let dt = Utc.with_ymd_and_hms(2026, 12, 2, 10, 0, 0).unwrap();

        assert_eq!(
            expand_series_pattern_at("CUST-.YYYY.-", 1, dt),
            "CUST-2026-00001"
        );
        assert_eq!(
            expand_series_pattern_at("ACC-SINV-.YYYY.-", 7, dt),
            "ACC-SINV-2026-00007"
        );
        assert_eq!(
            expand_series_pattern_at("ACC-GLE-.YYYY.-.#####", 12, dt),
            "ACC-GLE-2026-00012"
        );
        assert_eq!(
            expand_series_pattern_at("DUNN-.MM.-.YY.-", 3, dt),
            "DUNN-12-26-00003"
        );
        assert_eq!(
            expand_series_pattern_at("QA-MEET-.YY.-.MM.-.DD.-.###", 5, dt),
            "QA-MEET-26-12-02-005"
        );
        assert_eq!(
            expand_series_pattern_at("MPS.YY.-.######", 9, dt),
            "MPS26-000009"
        );
        assert_eq!(
            expand_series_pattern_at("UT-abc123-.#####", 1, dt),
            "UT-abc123-00001"
        );
        assert_eq!(
            expand_series_pattern_at("ACC-PT-LNK-.###.", 4, dt),
            "ACC-PT-LNK-004"
        );
        assert_eq!(expand_series_pattern_at("HR-EMP-", 2, dt), "HR-EMP-00002");
        assert_eq!(
            expand_series_pattern_at("V1.0-.YYYY.-", 1, dt),
            "V1.0-2026-00001"
        );
    }
    #[test]
    fn preview_numbering_pattern_supports_indonesian_and_legacy_tokens() {
        let dt = Utc.with_ymd_and_hms(2026, 12, 2, 10, 0, 0).unwrap();
        assert_eq!(format_roman_month(1), "I");
        assert_eq!(format_roman_month(4), "IV");
        assert_eq!(format_roman_month(9), "IX");
        assert_eq!(format_roman_month(12), "XII");
        assert_eq!(
            preview_numbering_pattern("PO/CV/{YYYY}/{ROMAN_MM}/{####}", 1, dt),
            "PO/CV/2026/XII/0001"
        );
        assert_eq!(
            preview_numbering_pattern("SJ/{YYYY}/{####}", 1, dt),
            "SJ/2026/0001"
        );
        assert_eq!(
            preview_numbering_pattern("INV/{YY}/{MM}/{DD}/{######}", 9, dt),
            "INV/26/12/02/000009"
        );
        assert_eq!(
            preview_numbering_pattern("ACC-SINV-.YYYY.-.#####", 7, dt),
            "ACC-SINV-2026-00007"
        );
    }

    #[test]
    fn blueprint_series_key_resets_monthly_yearly_and_scopes_per_company() {
        let dec_2026 = Utc.with_ymd_and_hms(2026, 12, 2, 10, 0, 0).unwrap();
        let jan_2027 = Utc.with_ymd_and_hms(2027, 1, 2, 10, 0, 0).unwrap();
        let dec_2027 = Utc.with_ymd_and_hms(2027, 12, 2, 10, 0, 0).unwrap();

        let monthly_a = custom_pattern_series_key(
            "PT Contoh",
            "sales_invoice",
            "INV/{YYYY}/{ROMAN_MM}/{####}",
            dec_2026,
        );
        let monthly_b = custom_pattern_series_key(
            "PT Contoh",
            "sales_invoice",
            "INV/{YYYY}/{ROMAN_MM}/{####}",
            jan_2027,
        );
        assert_ne!(monthly_a, monthly_b);
        assert!(monthly_a.len() <= 140);

        let yearly_2026 =
            custom_pattern_series_key("PT Contoh", "delivery_note", "SJ/{YYYY}/{####}", dec_2026);
        let yearly_2027 =
            custom_pattern_series_key("PT Contoh", "delivery_note", "SJ/{YYYY}/{####}", dec_2027);
        assert_ne!(yearly_2026, yearly_2027);

        let other_company =
            custom_pattern_series_key("PT Lain", "delivery_note", "SJ/{YYYY}/{####}", dec_2026);
        assert_ne!(yearly_2026, other_company);
    }
}
