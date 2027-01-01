//! Dashboard/Chart/Number Card computation and Indonesian Module Onboarding (Tahap 3-I).

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use chrono::{NaiveDate, Utc};
use countimo_metadata::{DoctypeSpec, FieldType};
use countimo_rbac::{AuthorizedTx, RlsCompiler};
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::{PgConnection, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::authz;
use crate::lifecycle::ensure_policy;
use crate::reports_routes::RunReportRequest;

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn json_map(value: Option<String>) -> Result<Map<String, Value>, ServerError> {
    let Some(raw) = nonempty(value) else {
        return Ok(Map::new());
    };
    let parsed: Value = serde_json::from_str(&raw)
        .map_err(|err| validation(format!("filters_json tidak valid: {err}")))?;
    match parsed {
        Value::Object(map) => Ok(map),
        Value::Null => Ok(Map::new()),
        _ => Err(validation("filters_json harus berupa objek JSON")),
    }
}

fn bind_filter_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => if *flag { "1" } else { "0" }.to_owned(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn build_where(
    spec: &DoctypeSpec,
    filters: &Map<String, Value>,
    company: Option<&str>,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    bindings: &mut Vec<String>,
) -> Result<String, ServerError> {
    let mut conditions = Vec::new();
    let field_names: Vec<&str> = spec.fields.iter().map(|f| f.fieldname.as_str()).collect();
    for (key, value) in filters {
        if !field_names.contains(&key.as_str()) {
            return Err(validation(format!(
                "filter '{}' tidak ada pada DocType '{}'",
                key, spec.name
            )));
        }
        bindings.push(bind_filter_value(value));
        conditions.push(format!("\"{key}\"::text = ${}", bindings.len()));
    }
    if let Some(company) = company.filter(|value| !value.trim().is_empty())
        && field_names.contains(&"company")
        && !filters.contains_key("company")
    {
        bindings.push(company.to_owned());
        conditions.push(format!("company = ${}", bindings.len()));
    }
    if from_date.is_some() || to_date.is_some() {
        let date_field = [
            "posting_date",
            "transaction_date",
            "report_date",
            "date",
            "creation",
        ]
        .into_iter()
        .find(|candidate| field_names.contains(candidate) || *candidate == "creation");
        if let Some(date_field) = date_field {
            let column = if date_field == "creation" {
                "creation::date"
            } else {
                date_field
            };
            if let Some(from_date) = from_date {
                bindings.push(from_date.to_string());
                conditions.push(format!("{column} >= ${}::date", bindings.len()));
            }
            if let Some(to_date) = to_date {
                bindings.push(to_date.to_string());
                conditions.push(format!("{column} <= ${}::date", bindings.len()));
            }
        }
    }
    if conditions.is_empty() {
        Ok("TRUE".to_owned())
    } else {
        Ok(conditions.join(" AND "))
    }
}

fn ensure_readable_field(
    spec: &DoctypeSpec,
    field: &str,
    max_readable_permlevel: u32,
) -> Result<(), ServerError> {
    let fspec = spec
        .fields
        .iter()
        .find(|f| f.fieldname == field)
        .ok_or_else(|| validation(format!("field '{}' tidak ada pada {}", field, spec.name)))?;
    if fspec.permlevel > max_readable_permlevel {
        return Err(ServerError::Forbidden(format!(
            "kolom '{}' pada {} berada di luar permlevel akun Anda",
            field, spec.name
        )));
    }
    Ok(())
}

fn ensure_numeric_field(
    spec: &DoctypeSpec,
    field: &str,
    max_readable_permlevel: u32,
) -> Result<(), ServerError> {
    let fspec = spec
        .fields
        .iter()
        .find(|f| f.fieldname == field)
        .ok_or_else(|| validation(format!("field '{}' tidak ada pada {}", field, spec.name)))?;
    if fspec.permlevel > max_readable_permlevel {
        return Err(ServerError::Forbidden(format!(
            "kolom '{}' pada {} berada di luar permlevel akun Anda",
            field, spec.name
        )));
    }
    if !matches!(
        fspec.fieldtype,
        FieldType::Currency | FieldType::Float | FieldType::Percent | FieldType::Int
    ) {
        return Err(validation(format!(
            "field '{}' pada {} bukan numerik",
            field, spec.name
        )));
    }
    Ok(())
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/dashboards", get(list_dashboards))
        .route("/api/v1/dashboards/{name}", get(get_dashboard))
        .route("/api/v1/dashboard-charts", get(list_charts))
        .route(
            "/api/v1/dashboard-charts/{name}/data",
            get(chart_data).post(chart_data),
        )
        .route("/api/v1/dashboard-charts/{name}/sync", post(sync_chart))
        .route("/api/v1/number-cards", get(list_number_cards))
        .route(
            "/api/v1/number-cards/{name}/value",
            get(number_card_value).post(number_card_value),
        )
        .route(
            "/api/v1/number-cards/{name}/compute",
            post(number_card_value),
        )
        .route("/api/v1/onboarding", get(list_onboarding))
        .route("/api/v1/onboarding/modules", get(list_onboarding))
        .route(
            "/api/v1/onboarding/{name}/steps/{step}/complete",
            post(complete_onboarding_step),
        )
}

#[derive(Debug, Default, Deserialize)]
struct QueryFilters {
    company: Option<String>,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
}

async fn run_known_report(
    state: &AppState,
    principal: &AuthPrincipal,
    report_name: &str,
    company: &str,
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
) -> Result<Value, ServerError> {
    let normalized = report_name
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    let request = RunReportRequest {
        company: company.to_owned(),
        from_date,
        to_date,
    };
    match normalized.as_str() {
        "trial_balance" => crate::reports_routes::trial_balance(state, principal, &request).await,
        "general_ledger" => crate::reports_routes::general_ledger(state, principal, &request).await,
        "profit_and_loss" => {
            crate::reports_routes::profit_and_loss(state, principal, &request).await
        }
        "balance_sheet" => crate::reports_routes::balance_sheet(state, principal, &request).await,
        "cash_flow" => crate::reports_routes::cash_flow(state, principal, &request).await,
        "accounts_aging" => crate::reports_routes::accounts_aging(state, principal, &request).await,
        "manufacturing_cost" => {
            crate::reports_routes::manufacturing_cost(state, principal, &request).await
        }
        "work_order_progress" => {
            crate::reports_routes::work_order_progress(state, principal, &request).await
        }
        "project_cost_summary" | "timesheet_cost_summary" => {
            crate::reports_routes::project_cost_summary(state, principal, &request).await
        }
        _ => Err(validation(format!(
            "laporan '{}' belum didukung untuk chart/number card",
            report_name
        ))),
    }
}

async fn compute_chart(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
    query: &QueryFilters,
) -> Result<Value, ServerError> {
    let row = {
        let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
        let row = sqlx::query(
            "SELECT chart_name, chart_type, report_name, use_report_chart, document_type, \
                    based_on, value_based_on, group_by_type, group_by_based_on, \
                    aggregate_function_based_on, number_of_groups, filters_json \
             FROM doc_dashboard_chart WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| {
            ServerError::NotFound(format!("Dashboard Chart '{name}' tidak ditemukan"))
        })?;
        tx.commit().await?;
        row
    };
    let chart_name: Option<String> = row.try_get("chart_name")?;
    let chart_type: Option<String> = row.try_get("chart_type")?;
    let report_name: Option<String> = row.try_get("report_name")?;
    let use_report_chart: bool = row.try_get("use_report_chart").unwrap_or(false);
    let document_type: Option<String> = row.try_get("document_type")?;
    let based_on: Option<String> = nonempty(row.try_get("based_on")?);
    let value_based_on: Option<String> = nonempty(row.try_get("value_based_on")?);
    let group_by_type: Option<String> = nonempty(row.try_get("group_by_type")?);
    let group_by_based_on: Option<String> = nonempty(row.try_get("group_by_based_on")?);
    let aggregate_field: Option<String> = nonempty(row.try_get("aggregate_function_based_on")?);
    let number_of_groups: i64 = row
        .try_get::<Option<i64>, _>("number_of_groups")?
        .unwrap_or(20);
    let filters = json_map(row.try_get("filters_json")?)?;
    let label = chart_name.unwrap_or_else(|| name.to_owned());

    if use_report_chart || chart_type.as_deref() == Some("Report") {
        let report_name =
            report_name.ok_or_else(|| validation("Report chart wajib memiliki report_name"))?;
        let company = query
            .company
            .clone()
            .or_else(|| {
                filters
                    .get("company")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .or_else(|| principal.allowed_companies.first().cloned())
            .ok_or_else(|| validation("company wajib untuk chart Report"))?;
        let report = run_known_report(
            state,
            principal,
            &report_name,
            &company,
            query.from_date,
            query.to_date,
        )
        .await?;
        let rows = report
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let total = Decimal::from(rows.len() as u64);
        return Ok(json!({
            "name": name,
            "chart_name": label,
            "chart_type": "Report",
            "report": report,
            "labels": [label],
            "values": [total],
            "datasets": [{"name": label, "values": [total]}],
            "rows": rows,
            "total": total,
        }));
    }

    let document_type =
        document_type.ok_or_else(|| validation("Dashboard Chart wajib memiliki document_type"))?;
    let spec = state.registry.get_by_name(&document_type).ok_or_else(|| {
        validation(format!(
            "DocType '{}' tidak dikenal untuk chart",
            document_type
        ))
    })?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Read).await?;
    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let mut bindings = Vec::new();
    let mut where_clause = build_where(
        spec,
        &filters,
        query.company.as_deref(),
        query.from_date,
        query.to_date,
        &mut bindings,
    )?;
    let rls = RlsCompiler::compile_where_with_offset(
        principal,
        spec,
        perm.if_owner_only,
        &scopes,
        bindings.len() + 1,
    );
    if !rls.sql_where_fragment.is_empty() {
        where_clause = format!("({where_clause}) AND ({})", rls.sql_where_fragment);
        bindings.extend(rls.bind_values);
    }
    let table = format!("doc_{}", spec.slug);
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();

    let mut labels: Vec<String> = Vec::new();
    let mut values: Vec<Decimal> = Vec::new();
    let mut rows_out: Vec<Value> = Vec::new();
    let effective_type = chart_type.clone().unwrap_or_else(|| {
        if group_by_based_on.is_some() {
            "Group By".to_owned()
        } else {
            "Count".to_owned()
        }
    });

    if effective_type == "Group By" || (group_by_based_on.is_some() && effective_type != "Report") {
        let group_field = group_by_based_on
            .or(based_on.clone())
            .ok_or_else(|| validation("chart Group By wajib memiliki group_by_based_on"))?;
        ensure_readable_field(spec, &group_field, perm.max_readable_permlevel)?;
        let aggregate = group_by_type.unwrap_or_else(|| "Count".to_owned());
        let value_expr = match aggregate.as_str() {
            "Sum" | "Average" => {
                let field = aggregate_field
                    .or(value_based_on)
                    .or(based_on)
                    .ok_or_else(|| validation("chart Sum/Average wajib memiliki field agregasi"))?;
                ensure_numeric_field(spec, &field, perm.max_readable_permlevel)?;
                if aggregate == "Sum" {
                    format!("COALESCE(SUM(\"{field}\"::numeric), 0)")
                } else {
                    format!("COALESCE(AVG(\"{field}\"::numeric), 0)")
                }
            }
            _ => "COUNT(*)".to_owned(),
        };
        let limit = number_of_groups.clamp(1, 500);
        let sql = format!(
            "SELECT COALESCE(\"{group_field}\"::text, '(Kosong)') AS grp, \
                    COALESCE(({value_expr})::numeric, 0) AS val \
             FROM \"{table}\" WHERE {where_clause} \
             GROUP BY \"{group_field}\" ORDER BY \"{group_field}\" NULLS LAST LIMIT {limit}"
        );
        let mut sql_query = sqlx::query(&sql);
        for binding in &bindings {
            sql_query = sql_query.bind(binding);
        }
        for row in sql_query.fetch_all(&mut *conn).await? {
            let grp: String = row.try_get("grp")?;
            let val: Decimal = row.try_get("val")?;
            labels.push(grp.clone());
            values.push(val);
            rows_out.push(json!({"label": grp, "value": val}));
        }
    } else if effective_type == "Sum" || effective_type == "Average" {
        let field = aggregate_field
            .or(value_based_on)
            .or(based_on)
            .ok_or_else(|| validation("chart Sum/Average wajib memiliki field nilai"))?;
        ensure_numeric_field(spec, &field, perm.max_readable_permlevel)?;
        let expr = if effective_type == "Sum" {
            "SUM"
        } else {
            "AVG"
        };
        let sql = format!(
            "SELECT COALESCE(({expr}(\"{field}\"::numeric))::numeric, 0) AS val \
             FROM \"{table}\" WHERE {where_clause}"
        );
        let mut sql_query = sqlx::query(&sql);
        for binding in &bindings {
            sql_query = sql_query.bind(binding);
        }
        let val: Decimal = sql_query.fetch_one(&mut *conn).await?.try_get("val")?;
        labels.push(label.clone());
        values.push(val);
        rows_out.push(json!({"label": label, "value": val}));
    } else {
        let sql = format!("SELECT COUNT(*) AS val FROM \"{table}\" WHERE {where_clause}");
        let mut sql_query = sqlx::query(&sql);
        for binding in &bindings {
            sql_query = sql_query.bind(binding);
        }
        let count: i64 = sql_query.fetch_one(&mut *conn).await?.try_get("val")?;
        let val = Decimal::from(count);
        labels.push(label.clone());
        values.push(val);
        rows_out.push(json!({"label": label, "value": val}));
    }
    tx.commit().await?;
    let total: Decimal = values.iter().copied().sum();
    Ok(json!({
        "name": name,
        "chart_name": label,
        "chart_type": effective_type,
        "labels": labels,
        "values": values,
        "datasets": [{"name": label, "values": values}],
        "rows": rows_out,
        "total": total,
    }))
}

async fn compute_card(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
    query: &QueryFilters,
) -> Result<Value, ServerError> {
    let row = {
        let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
        let row = sqlx::query(
            "SELECT label, type, report_name, method, function, aggregate_function_based_on, \
                    document_type, filters_json \
             FROM doc_number_card WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("Number Card '{name}' tidak ditemukan")))?;
        tx.commit().await?;
        row
    };
    let label: Option<String> = row.try_get("label")?;
    let label = label.unwrap_or_else(|| name.to_owned());
    let card_type: Option<String> = nonempty(row.try_get("type")?);
    let function: Option<String> = nonempty(row.try_get("function")?);
    let method: Option<String> = nonempty(row.try_get("method")?);
    let aggregate_field: Option<String> = nonempty(row.try_get("aggregate_function_based_on")?);
    let document_type: Option<String> = nonempty(row.try_get("document_type")?);
    let filters = json_map(row.try_get("filters_json")?)?;
    let card_type = card_type.unwrap_or_else(|| "Document Type".to_owned());

    if card_type == "Report" {
        let report_name = nonempty(row.try_get("report_name")?)
            .ok_or_else(|| validation("Number Card Report wajib memiliki report_name"))?;
        let company = query
            .company
            .clone()
            .or_else(|| {
                filters
                    .get("company")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .or_else(|| principal.allowed_companies.first().cloned())
            .ok_or_else(|| validation("company wajib untuk number card Report"))?;
        let report = run_known_report(
            state,
            principal,
            &report_name,
            &company,
            query.from_date,
            query.to_date,
        )
        .await?;
        let value = report
            .get("total_debit")
            .or_else(|| report.get("total_billing_amount"))
            .or_else(|| report.get("grand_total"))
            .or_else(|| report.get("total"))
            .cloned()
            .unwrap_or_else(|| json!(0));
        return Ok(json!({
            "name": name,
            "label": label,
            "type": card_type,
            "value": value,
            "report": report,
        }));
    }

    if card_type == "Custom" {
        let method =
            method.ok_or_else(|| validation("Number Card Custom wajib memiliki method"))?;
        let parts: Vec<&str> = method.split(':').collect();
        if parts.len() < 2 {
            return Err(validation(
                "method Number Card Custom harus berformat count:<DocType> atau sum:<DocType>:<field>",
            ));
        }
        let function = match parts[0].to_ascii_lowercase().as_str() {
            "count" => "Count".to_owned(),
            "sum" => "Sum".to_owned(),
            "average" | "avg" => "Average".to_owned(),
            _ => {
                return Err(validation(format!(
                    "fungsi '{}' pada method Number Card belum didukung",
                    parts[0]
                )));
            }
        };
        let document_type = parts[1].trim().to_owned();
        let field = parts.get(2).map(|value| (*value).trim().to_owned());
        let module = QueryFilters {
            company: query.company.clone(),
            from_date: query.from_date,
            to_date: query.to_date,
        };
        return compute_document_card(
            state,
            principal,
            name,
            &label,
            &document_type,
            &function,
            field.as_deref(),
            &filters,
            &module,
        )
        .await;
    }

    let document_type =
        document_type.ok_or_else(|| validation("Number Card wajib memiliki document_type"))?;
    compute_document_card(
        state,
        principal,
        name,
        &label,
        &document_type,
        &function.unwrap_or_else(|| "Count".to_owned()),
        aggregate_field.as_deref(),
        &filters,
        query,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn compute_document_card(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
    label: &str,
    document_type: &str,
    function: &str,
    aggregate_field: Option<&str>,
    filters: &Map<String, Value>,
    query: &QueryFilters,
) -> Result<Value, ServerError> {
    let spec = state.registry.get_by_name(document_type).ok_or_else(|| {
        validation(format!(
            "DocType '{}' tidak dikenal untuk number card",
            document_type
        ))
    })?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Read).await?;
    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let mut bindings = Vec::new();
    let mut where_clause = build_where(
        spec,
        filters,
        query.company.as_deref(),
        query.from_date,
        query.to_date,
        &mut bindings,
    )?;
    let rls = RlsCompiler::compile_where_with_offset(
        principal,
        spec,
        perm.if_owner_only,
        &scopes,
        bindings.len() + 1,
    );
    if !rls.sql_where_fragment.is_empty() {
        where_clause = format!("({where_clause}) AND ({})", rls.sql_where_fragment);
        bindings.extend(rls.bind_values);
    }
    let table = format!("doc_{}", spec.slug);
    let sql = match function {
        "Count" => format!("SELECT COUNT(*)::numeric AS val FROM \"{table}\" WHERE {where_clause}"),
        "Sum" | "Average" | "Minimum" | "Maximum" => {
            let field = aggregate_field
                .ok_or_else(|| validation("aggregate_function_based_on wajib diisi"))?;
            ensure_numeric_field(spec, field, perm.max_readable_permlevel)?;
            let expr = match function {
                "Sum" => "SUM",
                "Average" => "AVG",
                "Minimum" => "MIN",
                _ => "MAX",
            };
            format!(
                "SELECT COALESCE(({expr}(\"{field}\"::numeric))::numeric, 0) AS val \
                 FROM \"{table}\" WHERE {where_clause}"
            )
        }
        other => {
            return Err(validation(format!(
                "fungsi Number Card '{}' belum didukung",
                other
            )));
        }
    };
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let mut sql_query = sqlx::query(&sql);
    for binding in &bindings {
        sql_query = sql_query.bind(binding);
    }
    let value: Decimal = sql_query
        .fetch_one(&mut **tx.tx_mut())
        .await?
        .try_get("val")?;
    tx.commit().await?;
    Ok(json!({
        "name": name,
        "label": label,
        "type": "Document Type",
        "function": function,
        "document_type": document_type,
        "value": value,
    }))
}

async fn list_dashboards(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "dashboard", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, dashboard_name, is_default, is_standard, module \
         FROM doc_dashboard ORDER BY is_default DESC, dashboard_name",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "dashboard_name": row.try_get::<Option<String>, _>("dashboard_name").ok().flatten(),
                "is_default": row.try_get::<bool, _>("is_default").ok(),
                "is_standard": row.try_get::<bool, _>("is_standard").ok(),
                "module": row.try_get::<Option<String>, _>("module").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({"items": items, "total": total})))
}

async fn get_dashboard(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<QueryFilters>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "dashboard", PermissionAction::Read).await?;
    let (dashboard_name, module, charts, cards) = {
        let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
        let conn: &mut PgConnection = tx.tx_mut();
        let row = sqlx::query("SELECT dashboard_name, module FROM doc_dashboard WHERE name = $1")
            .bind(&name)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| ServerError::NotFound(format!("Dashboard '{name}' tidak ditemukan")))?;
        let charts: Vec<String> = sqlx::query_scalar(
            "SELECT chart FROM doc_dashboard_chart_link \
             WHERE parent = $1 AND parenttype = 'Dashboard' ORDER BY idx, name",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        let cards: Vec<String> = sqlx::query_scalar(
            "SELECT card FROM doc_number_card_link \
             WHERE parent = $1 AND parenttype = 'Dashboard' ORDER BY idx, name",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        tx.commit().await?;
        (
            row.try_get::<Option<String>, _>("dashboard_name")?,
            row.try_get::<Option<String>, _>("module")?,
            charts,
            cards,
        )
    };
    let mut chart_values = Vec::new();
    for chart in charts {
        let mut value = compute_chart(&state, &principal, &chart, &query).await?;
        if let Some(object) = value.as_object_mut() {
            object.insert("chart".to_owned(), json!(chart));
        }
        chart_values.push(value);
    }
    let mut card_values = Vec::new();
    for card in cards {
        let mut value = compute_card(&state, &principal, &card, &query).await?;
        if let Some(object) = value.as_object_mut() {
            object.insert("card".to_owned(), json!(card));
        }
        card_values.push(value);
    }
    Ok(Json(json!({
        "name": name,
        "dashboard_name": dashboard_name,
        "module": module,
        "charts": chart_values,
        "cards": card_values,
    })))
}

async fn list_charts(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "dashboard_chart",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, chart_name, chart_type, document_type, report_name \
         FROM doc_dashboard_chart ORDER BY chart_name, name",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "chart_name": row.try_get::<Option<String>, _>("chart_name").ok().flatten(),
                "chart_type": row.try_get::<Option<String>, _>("chart_type").ok().flatten(),
                "document_type": row.try_get::<Option<String>, _>("document_type").ok().flatten(),
                "report_name": row.try_get::<Option<String>, _>("report_name").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({"items": items, "total": total})))
}

async fn chart_data(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<QueryFilters>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "dashboard_chart",
        PermissionAction::Read,
    )
    .await?;
    Ok(Json(
        compute_chart(&state, &principal, &name, &query).await?,
    ))
}

async fn sync_chart(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<QueryFilters>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "dashboard_chart",
        PermissionAction::Write,
    )
    .await?;
    let mut value = compute_chart(&state, &principal, &name, &query).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    sqlx::query(
        "UPDATE doc_dashboard_chart SET last_synced_on = NOW(), modified = NOW() WHERE name = $1",
    )
    .bind(&name)
    .execute(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    if let Some(object) = value.as_object_mut() {
        object.insert("synced_at".to_owned(), json!(Utc::now().to_rfc3339()));
    }
    Ok(Json(value))
}

async fn list_number_cards(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "number_card", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, label, type, document_type, function FROM doc_number_card \
         ORDER BY label, name",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "label": row.try_get::<Option<String>, _>("label").ok().flatten(),
                "type": row.try_get::<Option<String>, _>("type").ok().flatten(),
                "document_type": row.try_get::<Option<String>, _>("document_type").ok().flatten(),
                "function": row.try_get::<Option<String>, _>("function").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({"items": items, "total": total})))
}

async fn number_card_value(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<QueryFilters>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "number_card", PermissionAction::Read).await?;
    Ok(Json(compute_card(&state, &principal, &name, &query).await?))
}

// ---------------------------------------------------------------------------
// Module Onboarding (Bahasa Indonesia) — 9 modul / 69 langkah
// ---------------------------------------------------------------------------

type OnboardingSeed = (
    &'static str,
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const ONBOARDING_SEED: &[OnboardingSeed] = &[
    (
        "SETUP",
        "Setup",
        "Panduan Memulai Pengaturan Perusahaan",
        &[
            (
                "Isi data perusahaan",
                "Lengkapi nama, alamat, NPWP, dan mata uang perusahaan.",
            ),
            (
                "Buat bagan akun",
                "Siapkan akun aset, liabilitas, ekuitas, pendapatan, dan beban.",
            ),
            (
                "Atur gudang",
                "Buat gudang bahan baku, barang jadi, dan gudang transit.",
            ),
            (
                "Tetapkan tahun fiskal",
                "Tentukan periode tahun fiskal berjalan.",
            ),
            (
                "Atur pajak",
                "Periksa tarif PPN dan PPh pada templat pajak.",
            ),
            (
                "Atur mata uang",
                "Pastikan mata uang dasar dan kurs transaksi benar.",
            ),
            (
                "Buat pengguna dan peran",
                "Undang staf dan tetapkan peran sesuai tugasnya.",
            ),
            (
                "Periksa pengaturan cetak",
                "Pilih format cetak faktur dan dokumen internal.",
            ),
        ],
    ),
    (
        "ACCOUNTS",
        "Accounts",
        "Panduan Akuntansi dan Buku Besar",
        &[
            (
                "Periksa saldo awal",
                "Masukkan saldo awal kas, bank, piutang, utang, dan persediaan.",
            ),
            (
                "Uji jurnal umum",
                "Buat jurnal umum berpasangan untuk memastikan buku besar seimbang.",
            ),
            (
                "Atur piutang pelanggan",
                "Lengkapi data pelanggan dan batas kredit.",
            ),
            (
                "Atur utang pemasok",
                "Lengkapi data pemasok dan termin pembayaran.",
            ),
            (
                "Terbitkan faktur penjualan",
                "Buat dan kirim faktur penjualan pertama.",
            ),
            (
                "Catat faktur pembelian",
                "Catat pembelian barang atau jasa dari pemasok.",
            ),
            (
                "Rekonsiliasi pembayaran",
                "Cocokkan pembayaran masuk dan keluar dengan bank.",
            ),
            (
                "Tutup periode bulanan",
                "Periksa laporan laba rugi lalu jalankan tutup buku.",
            ),
        ],
    ),
    (
        "STOCK",
        "Stock",
        "Panduan Persediaan dan Gudang",
        &[
            (
                "Daftarkan barang",
                "Buat data barang dengan satuan, kategori, dan metode valuasi.",
            ),
            (
                "Terima barang pertama",
                "Catat penerimaan barang dari pemasok ke gudang.",
            ),
            (
                "Pindahkan stok antargudang",
                "Gunakan mutasi stok untuk memindahkan barang ke gudang tujuan.",
            ),
            (
                "Atur nomor seri dan batch",
                "Aktifkan pelacakan seri atau batch bila diperlukan.",
            ),
            (
                "Lakukan stok opname",
                "Gunakan rekonsiliasi stok untuk mencatat hasil hitung fisik.",
            ),
            (
                "Proses pesanan material",
                "Buat permintaan barang lalu siapkan daftar ambil.",
            ),
            (
                "Kirim barang ke pelanggan",
                "Buat surat jalan dan periksa pengurangan stok.",
            ),
            (
                "Tinjau kartu stok",
                "Periksa mutasi dan nilai persediaan setiap barang.",
            ),
        ],
    ),
    (
        "BUYING",
        "Buying",
        "Panduan Pembelian dan Pemasok",
        &[
            (
                "Daftarkan pemasok",
                "Lengkapi profil pemasok, kontak, dan mata uang.",
            ),
            (
                "Buat permintaan penawaran",
                "Kirim permintaan penawaran kepada beberapa pemasok.",
            ),
            (
                "Bandingkan penawaran",
                "Masukkan penawaran pemasok dan pilih yang terbaik.",
            ),
            (
                "Terbitkan pesanan pembelian",
                "Buat pesanan pembelian yang disetujui.",
            ),
            (
                "Terima barang pesanan",
                "Catat penerimaan barang sesuai pesanan pembelian.",
            ),
            (
                "Tolak barang cacat",
                "Catat barang yang ditolak ke gudang penolakan.",
            ),
            (
                "Catat faktur pembelian",
                "Buat faktur pembelian dari penerimaan barang.",
            ),
            (
                "Jadwalkan pembayaran utang",
                "Periksa jatuh tempo dan siapkan pembayaran pemasok.",
            ),
        ],
    ),
    (
        "SELLING",
        "Selling",
        "Panduan Penjualan dan Pelanggan",
        &[
            (
                "Daftarkan pelanggan",
                "Lengkapi profil pelanggan, alamat, dan termin pembayaran.",
            ),
            (
                "Buat penawaran penjualan",
                "Siapkan penawaran harga untuk calon pelanggan.",
            ),
            (
                "Konfirmasi pesanan penjualan",
                "Ubah penawaran menjadi pesanan penjualan.",
            ),
            (
                "Buat faktur proforma",
                "Terbitkan faktur proforma atau uang muka bila diminta.",
            ),
            (
                "Kirim barang",
                "Buat surat jalan untuk mengirim barang ke pelanggan.",
            ),
            (
                "Terbitkan faktur penjualan",
                "Tagih pelanggan dengan faktur penjualan resmi.",
            ),
            (
                "Gunakan kasir POS",
                "Catat penjualan langsung dan cetak struk kasir.",
            ),
            (
                "Terima pembayaran",
                "Catat penerimaan pembayaran dan pelunasan piutang.",
            ),
        ],
    ),
    (
        "MANUFACTURING",
        "Manufacturing",
        "Panduan Produksi dan Manufaktur",
        &[
            (
                "Buat daftar bahan baku",
                "Susun BOM untuk produk jadi dan sub-perakitan.",
            ),
            (
                "Atur stasiun kerja",
                "Lengkapi workstation dan tarif biaya per jam.",
            ),
            (
                "Tetapkan operasi produksi",
                "Tentukan urutan operasi dan waktu standarnya.",
            ),
            (
                "Buat rencana produksi",
                "Rencanakan jumlah produksi berdasarkan pesanan.",
            ),
            (
                "Terbitkan perintah kerja",
                "Buat Work Order dari rencana produksi.",
            ),
            (
                "Catat kartu kerja",
                "Isi waktu aktual dan kuantitas selesai per operasi.",
            ),
            (
                "Pindahkan bahan ke produksi",
                "Gunakan transfer material untuk bahan baku.",
            ),
            (
                "Selesaikan barang jadi",
                "Catat penerimaan barang jadi dan periksa HPP.",
            ),
        ],
    ),
    (
        "ASSETS",
        "Assets",
        "Panduan Aset Tetap",
        &[
            (
                "Daftarkan kategori aset",
                "Atur akun perolehan, akumulasi, dan beban penyusutan.",
            ),
            (
                "Buat kartu aset",
                "Catat aset baru beserta tanggal perolehan dan masa manfaat.",
            ),
            (
                "Atur jadwal penyusutan",
                "Periksa jadwal garis lurus atau saldo menurun.",
            ),
            (
                "Catat perpindahan aset",
                "Dokumentasikan lokasi dan penanggung jawab aset.",
            ),
            (
                "Sesuaikan nilai aset",
                "Catat revaluasi atau penyesuaian nilai aset.",
            ),
            (
                "Catat kapitalisasi aset",
                "Tambahkan komponen biaya ke nilai aset tetap.",
            ),
            (
                "Tinjau penyusutan bulanan",
                "Pastikan jurnal penyusutan terbentuk otomatis.",
            ),
        ],
    ),
    (
        "CRM",
        "CRM",
        "Panduan Hubungan Pelanggan",
        &[
            (
                "Masukkan prospek baru",
                "Catat calon pelanggan dari formulir atau pameran.",
            ),
            (
                "Tindak lanjuti prospek",
                "Perbarui status dan catatan komunikasi prospek.",
            ),
            (
                "Ubah prospek menjadi peluang",
                "Buat peluang penjualan dari prospek terverifikasi.",
            ),
            (
                "Isi nilai peluang",
                "Lengkapi perkiraan nilai dan tanggal penutupan peluang.",
            ),
            (
                "Buat penawaran peluang",
                "Terbitkan penawaran dari peluang yang aktif.",
            ),
            (
                "Catat aktivitas pelanggan",
                "Dokumentasikan kunjungan dan panggilan pelanggan.",
            ),
            (
                "Tutup peluang berhasil",
                "Tandai peluang menang dan lanjutkan ke pesanan.",
            ),
        ],
    ),
    (
        "PROJECTS",
        "Projects",
        "Panduan Proyek dan Laporan Waktu",
        &[
            (
                "Buat proyek baru",
                "Catat nama proyek, pelanggan, dan anggaran biaya.",
            ),
            (
                "Susun tugas proyek",
                "Pecah pekerjaan proyek menjadi tugas yang terukur.",
            ),
            (
                "Tetapkan penanggung jawab",
                "Tugaskan staf pada setiap tugas proyek.",
            ),
            (
                "Catat timesheet",
                "Isi jam kerja harian beserta tarif biaya dan tagihan.",
            ),
            (
                "Setujui timesheet",
                "Kirim timesheet agar biaya tercatat pada proyek.",
            ),
            (
                "Pantau biaya proyek",
                "Tinjau ringkasan jam kerja dan biaya setiap tugas.",
            ),
            (
                "Selesaikan proyek",
                "Tutup proyek setelah seluruh tagihan diperiksa.",
            ),
        ],
    ),
];

async fn ensure_onboarding_seed(conn: &mut PgConnection, owner: &str) -> Result<(), ServerError> {
    for (key, module, title, steps) in ONBOARDING_SEED {
        let onboarding_name = format!("ONBOARDING-{key}");
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM doc_module_onboarding WHERE name = $1)",
        )
        .bind(&onboarding_name)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            sqlx::query(
                "INSERT INTO doc_module_onboarding \
                    (name, title, module, is_complete, owner, modified_by) \
                 VALUES ($1, $2, $3, FALSE, $4, $4)",
            )
            .bind(&onboarding_name)
            .bind(title)
            .bind(module)
            .bind(owner)
            .execute(&mut *conn)
            .await?;
            sqlx::query(
                "INSERT INTO doc_onboarding_permission \
                    (name, parent, parenttype, parentfield, idx, role) \
                 VALUES ($1, $2, 'Module Onboarding', 'allow_roles', 1, 'System Manager')",
            )
            .bind(format!("{onboarding_name}-ROLE-1"))
            .bind(&onboarding_name)
            .execute(&mut *conn)
            .await?;
        }
        for (index, (step_title, description)) in steps.iter().enumerate() {
            let step_name = format!("ONBOARDING-{key}-{:02}", index + 1);
            let step_exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM doc_onboarding_step WHERE name = $1)",
            )
            .bind(&step_name)
            .fetch_one(&mut *conn)
            .await?;
            if !step_exists {
                sqlx::query(
                    "INSERT INTO doc_onboarding_step \
                        (name, title, is_complete, is_skipped, description, action, \
                         action_label, module_onboarding, owner, modified_by) \
                     VALUES ($1, $2, FALSE, FALSE, $3, 'Go to Page', 'Buka', $4, $5, $5)",
                )
                .bind(&step_name)
                .bind(step_title)
                .bind(description)
                .bind(&onboarding_name)
                .bind(owner)
                .execute(&mut *conn)
                .await?;
            }
            if !exists {
                sqlx::query(
                    "INSERT INTO doc_onboarding_step_map \
                        (name, parent, parenttype, parentfield, idx, step, is_optional) \
                     VALUES ($1, $2, 'Module Onboarding', 'steps', $3, $4, FALSE)",
                )
                .bind(format!("{onboarding_name}-MAP-{:02}", index + 1))
                .bind(&onboarding_name)
                .bind(index as i32 + 1)
                .bind(&step_name)
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    Ok(())
}

async fn list_onboarding(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "module_onboarding",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    ensure_onboarding_seed(tx.tx_mut(), "Administrator").await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let modules = sqlx::query(
        "SELECT name, title, module, is_complete FROM doc_module_onboarding \
         ORDER BY name",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::with_capacity(modules.len());
    for module in modules {
        let name: String = module.try_get("name")?;
        let steps = sqlx::query(
            "SELECT s.name, s.title, s.description, s.action, s.action_label, \
                    s.is_complete, s.is_skipped \
             FROM doc_onboarding_step_map m \
             JOIN doc_onboarding_step s ON s.name = m.step \
             WHERE m.parent = $1 AND m.parenttype = 'Module Onboarding' \
             ORDER BY m.idx, m.name",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        let total_steps = steps.len();
        let completed_steps = steps
            .iter()
            .filter(|step| step.try_get::<bool, _>("is_complete").unwrap_or(false))
            .count();
        let step_items: Vec<Value> = steps
            .iter()
            .map(|step| {
                json!({
                    "name": step.try_get::<String, _>("name").ok(),
                    "title": step.try_get::<Option<String>, _>("title").ok().flatten(),
                    "description": step.try_get::<Option<String>, _>("description").ok().flatten(),
                    "action": step.try_get::<Option<String>, _>("action").ok().flatten(),
                    "action_label": step.try_get::<Option<String>, _>("action_label").ok().flatten(),
                    "is_complete": step.try_get::<bool, _>("is_complete").unwrap_or(false),
                    "is_skipped": step.try_get::<bool, _>("is_skipped").unwrap_or(false),
                })
            })
            .collect();
        items.push(json!({
            "name": name,
            "title": module.try_get::<Option<String>, _>("title")?,
            "module": module.try_get::<Option<String>, _>("module")?,
            "is_complete": module.try_get::<bool, _>("is_complete").unwrap_or(false),
            "steps": step_items,
            "completed_steps": completed_steps,
            "total_steps": total_steps,
        }));
    }
    tx.commit().await?;
    let total_steps: usize = items
        .iter()
        .map(|item| item["total_steps"].as_u64().unwrap_or(0) as usize)
        .sum();
    let total = items.len();
    Ok(Json(json!({
        "items": items,
        "total": total,
        "total_steps": total_steps,
        "bahasa": "id",
    })))
}

async fn complete_onboarding_step(
    State(state): State<AppState>,
    Path((name, step)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "module_onboarding",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    ensure_onboarding_seed(tx.tx_mut(), &principal.user_id).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let mapped: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM doc_onboarding_step_map m \
         JOIN doc_onboarding_step s ON s.name = m.step \
         WHERE m.parent = $1 AND m.step = $2 AND m.parenttype = 'Module Onboarding')",
    )
    .bind(&name)
    .bind(&step)
    .fetch_one(&mut *conn)
    .await?;
    if !mapped {
        return Err(ServerError::NotFound(format!(
            "langkah '{step}' tidak ditemukan pada onboarding '{name}'"
        )));
    }
    sqlx::query(
        "UPDATE doc_onboarding_step \
         SET is_complete = TRUE, is_skipped = FALSE, modified = NOW(), modified_by = $2 \
         WHERE name = $1",
    )
    .bind(&step)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    let counts: (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE s.is_complete OR s.is_skipped) \
         FROM doc_onboarding_step_map m \
         JOIN doc_onboarding_step s ON s.name = m.step \
         WHERE m.parent = $1 AND m.parenttype = 'Module Onboarding' AND COALESCE(m.is_optional, FALSE) = FALSE",
    )
    .bind(&name)
    .fetch_one(&mut *conn)
    .await?;
    let complete = counts.0 > 0 && counts.1 >= counts.0;
    sqlx::query(
        "UPDATE doc_module_onboarding \
         SET is_complete = $2, modified = NOW(), modified_by = $3 WHERE name = $1",
    )
    .bind(&name)
    .bind(complete)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(json!({
        "module_onboarding": name,
        "step": step,
        "is_complete": true,
        "module_complete": complete,
        "completed_steps": counts.1,
        "total_steps": counts.0,
    })))
}
