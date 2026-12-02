use chrono::Utc;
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

fn expand_series_pattern(pattern: &str, counter: i64) -> String {
    let now = Utc::now();
    let expanded = pattern
        .replace(".YYYY.", &format!(".{}.", now.format("%Y")))
        .replace(".YY.", &format!(".{}.", now.format("%y")))
        .replace(".MM.", &format!(".{}.", now.format("%m")))
        .replace(".DD.", &format!(".{}.", now.format("%d")))
        .replace(".YYYY", &now.format("%Y").to_string())
        .replace("YYYY", &now.format("%Y").to_string())
        .replace(".MM", &now.format("%m").to_string())
        .replace(".DD", &now.format("%d").to_string());

    // Find a contiguous run of `#` characters to replace with zero-padded counter.
    if let Some(start) = expanded.find('#') {
        let end = expanded[start..]
            .find(|c: char| c != '#')
            .map_or(expanded.len(), |offset| start + offset);
        let width = end - start;
        let num = format!("{counter:0width$}");
        let mut out = String::with_capacity(expanded.len());
        out.push_str(&expanded[..start]);
        out.push_str(&num);
        out.push_str(&expanded[end..]);
        out.replace("..", ".").replace(".-", "-")
    } else {
        let cleaned = expanded.replace("..", ".").replace(".-", "-");
        format!("{cleaned}{counter:05}")
    }
}

fn series_key_for_counter(pattern: &str) -> String {
    let now = Utc::now();
    pattern
        .replace(".YYYY.", &format!(".{}.", now.format("%Y")))
        .replace(".YY.", &format!(".{}.", now.format("%y")))
        .replace(".MM.", &format!(".{}.", now.format("%m")))
        .replace(".DD.", &format!(".{}.", now.format("%d")))
        .replace("YYYY", &now.format("%Y").to_string())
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
            let formatted = expand_format_pattern(pattern, payload);
            if formatted.trim().is_empty() {
                Ok(Uuid::new_v4().simple().to_string()[..12].to_owned())
            } else {
                Ok(formatted)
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
