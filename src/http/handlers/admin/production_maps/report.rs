use super::*;
use crate::core::production_map::output_stats::MAX_INTERVAL_DAYS;
use axum::extract::rejection::QueryRejection;
use chrono::NaiveDate;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportQuery {
    from: String,
    to: String,
}

pub async fn production_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<ReportQuery>, QueryRejection>,
) -> Result<Response, AdminError> {
    let principal = authorize_any_capability(
        &state,
        &headers,
        &[Capability::AdminAccess, Capability::BrigaderAccess],
    )
    .await?;
    let required = match principal.role {
        PrincipalRole::Admin => Capability::AdminAccess,
        PrincipalRole::Brigader => Capability::BrigaderAccess,
        _ => return Err(forbidden()),
    };
    require_capability(&state, &principal, required).await?;
    let invalid = || bad_request("production_report_invalid_dates");
    let Query(q) = query.map_err(|_| invalid())?;
    let date = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| invalid());
    let from = date(&q.from)?;
    let until = date(&q.to)?.succ_opt().ok_or_else(invalid)?;
    if !(1..=MAX_INTERVAL_DAYS).contains(&(until - from).num_days())
        || from < chrono::DateTime::UNIX_EPOCH.date_naive()
    {
        return Err(invalid());
    }
    let mut report = state
        .production_maps
        .production_report(
            &format!("{from}T00:00:00+05:00"),
            &format!("{until}T00:00:00+05:00"),
        )
        .await
        .map_err(production_map_error)?;
    report["author"] = serde_json::json!(principal.display_name);
    Ok((
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        axum::Json(report),
    )
        .into_response())
}
