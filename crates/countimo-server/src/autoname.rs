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
}
