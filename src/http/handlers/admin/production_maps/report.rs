use super::*;
use crate::core::production_map::output_stats::MAX_INTERVAL_DAYS;
use axum::extract::rejection::QueryRejection;
use chrono::NaiveDate;

use axum::{
    Extension, Router,
    routing::{get, post},
};
use mini_rs_reports::{Criteria, Format, Machine};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, Semaphore, watch};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportQuery {
    from: String,
    to: String,
}

async fn production_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(pool): Extension<Arc<Pool>>,
    query: Result<Query<ReportQuery>, QueryRejection>,
) -> Result<Response, AdminError> {
    let principal = authorize(&state, &headers).await?;
    let _slot = pool.read_slot()?;
    let invalid = || bad_request("production_report_invalid_dates");
    let Query(q) = query.map_err(|_| invalid())?;
    let (from, until) = bounds(&q.from, &q.to)?;
    let mut report = state
        .production_maps
        .production_report(&from, &until)
        .await
        .map_err(production_map_error)?;
    report["author"] = serde_json::json!(principal.display_name);
    Ok((
        [(axum::http::header::CACHE_CONTROL, "no-store")],
        axum::Json(report),
    )
        .into_response())
}

async fn authorize(state: &AppState, headers: &HeaderMap) -> Result<Principal, AdminError> {
    let principal = authorize_any_capability(
        state,
        headers,
        &[Capability::AdminAccess, Capability::BrigaderAccess, Capability::DirectorAccess],
    )
    .await?;
    let required = match principal.role {
        PrincipalRole::Director => Capability::DirectorAccess,
        PrincipalRole::Admin => Capability::AdminAccess,
        PrincipalRole::Brigader => Capability::BrigaderAccess,
        _ => return Err(forbidden()),
    };
    require_capability(state, &principal, required).await?;
    if principal.ref_.trim().is_empty() && principal.phone.trim().is_empty() {
        return Err(forbidden());
    }
    Ok(principal)
}

const BASE: &str = "/v1/mobile/admin/production-maps/production-report";
const RETENTION: Duration = Duration::from_secs(600);
const REUSE: Duration = Duration::from_secs(30);
const CACHE_BYTES: usize = 96 * 1024 * 1024;
const MAX_JOBS: usize = 64;
const MAX_PENDING: usize = 4;

pub fn report_routes() -> Router<AppState> {
    Router::new()
        .route(BASE, get(production_report))
        .route(&format!("{BASE}/matches"), post(matches))
        .route(&format!("{BASE}/exports"), post(create))
        .route(&format!("{BASE}/exports/{{id}}"), get(status))
        .route(
            &format!("{BASE}/exports/{{id}}/files/{{index}}"),
            get(download),
        )
        .layer(Extension(Arc::new(Pool {
            jobs: Mutex::new(HashMap::new()),
            render: Semaphore::new(1),
            reads: Arc::new(Semaphore::new(1)),
        })))
}

#[derive(Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Request {
    from: String,
    to: String,
    #[serde(default)]
    order_ids: Vec<String>,
    #[serde(default)]
    conditions: Vec<Criteria>,
    format: Option<Format>,
}

fn bounds(start: &str, end: &str) -> Result<(String, String), AdminError> {
    let invalid = || bad_request("production_report_invalid_dates");
    let date = |v: &str| {
        NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .ok()
            .filter(|d| v.len() == 10 && v == d.to_string())
            .ok_or_else(invalid)
    };
    let from = date(start)?;
    let until = date(end)?.succ_opt().ok_or_else(invalid)?;
    if !(1..=MAX_INTERVAL_DAYS).contains(&(until - from).num_days())
        || from < chrono::DateTime::UNIX_EPOCH.date_naive()
    {
        return Err(invalid());
    }
    Ok((
        format!("{from}T00:00:00+05:00"),
        format!("{until}T00:00:00+05:00"),
    ))
}

impl Request {
    fn parse(body: &[u8], export: bool) -> Result<Self, AdminError> {
        if body.len() > 512 * 1024 {
            return Err(bad_request("production_report_too_large"));
        }
        let mut req: Self = parse_json(body)?;
        if req.format.is_some() != export
            || req.order_ids.len() > 10000
            || req
                .order_ids
                .iter()
                .any(|id| id.is_empty() || id.len() > 256 || id.trim() != id)
            || req.conditions.len() > 32
            || !req.conditions.iter().all(Criteria::valid)
        {
            return Err(bad_request("production_report_invalid_filter"));
        }
        req.order_ids.sort_unstable();
        req.order_ids.dedup();
        bounds(&req.from, &req.to)?;
        Ok(req)
    }
    async fn load(&self, state: &AppState) -> Result<(Value, Vec<Machine>), AdminError> {
        let (from, until) = bounds(&self.from, &self.to)?;
        let data = state
            .production_maps
            .production_report_for(
                &from,
                &until,
                &self.order_ids,
                self.format.is_none(),
                self.conditions.iter().any(|c| !c.workers.is_empty()),
            )
            .await
            .map_err(production_map_error)?;
        use mini_rs_apparatus_contract::ExecutionOperation::*;
        let catalog = state
            .apparatus
            .list_runtime_projections()
            .await
            .map_err(canonical_apparatus_error)?
            .into_iter()
            .map(|p| Machine {
                id: p.apparatus_id.to_string(),
                name: p.display.display_name,
                family: match p.execution_profile.operation {
                    Print => "pechat",
                    Laminate => "laminatsiya",
                    Cut => "rezka",
                    Package => "paket",
                    Glue => "kley",
                }
                .into(),
            })
            .collect();
        Ok((data, catalog))
    }
}

struct Pool {
    jobs: Mutex<HashMap<String, Job>>,
    // At most one large export and one interactive lookup, including DB reads.
    render: Semaphore,
    reads: Arc<Semaphore>,
}
struct File {
    name: String,
    worker: Option<String>,
    mime: &'static str,
    bytes: Bytes,
}
struct Job {
    owner: (PrincipalRole, String, String),
    author: String,
    request: Request,
    revision: u64,
    finished: Option<Instant>,
    done: watch::Sender<bool>,
    files: Option<Vec<File>>,
}
impl Job {
    fn owned_by(&self, p: &Principal) -> bool {
        self.owner.0 == p.role && self.owner.1 == p.ref_ && self.owner.2 == p.phone
    }
    fn size(&self) -> usize {
        self.files.iter().flatten().map(|f| f.bytes.len()).sum()
    }
    fn response(&self, id: &str) -> Response {
        let mut meta = json!({"id":id,"status":"preparing"});
        if self.finished.is_some() {
            if let Some(files) = &self.files {
                meta["status"] = json!("ready");
                meta["files"] = json!(
                    files
                        .iter()
                        .enumerate()
                        .map(|(index, f)| json!({
                            "index":index,"name":f.name,"size":f.bytes.len(),"worker":f.worker
                        }))
                        .collect::<Vec<_>>()
                );
            } else {
                meta["status"] = json!("failed")
            }
        }
        (
            if self.finished.is_none() {
                StatusCode::ACCEPTED
            } else {
                StatusCode::OK
            },
            [(header::CACHE_CONTROL, "no-store")],
            Json(meta),
        )
            .into_response()
    }
}
fn busy() -> AdminError {
    too_many_requests("production_report_busy")
}
fn missing() -> AdminError {
    not_found("production_report_missing")
}
impl Pool {
    fn read_slot(&self) -> Result<tokio::sync::OwnedSemaphorePermit, AdminError> {
        self.reads.clone().try_acquire_owned().map_err(|_| busy())
    }
    async fn entries(&self) -> tokio::sync::MutexGuard<'_, HashMap<String, Job>> {
        let mut jobs = self.jobs.lock().await;
        jobs.retain(|_, j| j.finished.is_none_or(|t| t.elapsed() < RETENTION));
        jobs
    }
    async fn run(
        &self,
        state: AppState,
        req: Request,
        author: String,
    ) -> Result<Vec<File>, AdminError> {
        let _guard = self.render.acquire().await.map_err(|_| busy())?;
        let (mut data, catalog) = req.load(&state).await?;
        data["author"] = author.into();
        let period = if req.from == req.to {
            req.from
        } else {
            format!("{} – {}", req.from, req.to)
        };
        tokio::task::spawn_blocking(move || {
            mini_rs_reports::render(
                data,
                catalog,
                &req.conditions,
                req.format.unwrap(),
                &period,
                req.order_ids.len(),
                Instant::now() + Duration::from_secs(180),
            )
            .map(|items| {
                items
                    .into_iter()
                    .map(|a| File {
                        name: a.name,
                        worker: a.worker,
                        mime: a.mime,
                        bytes: a.bytes.into(),
                    })
                    .collect()
            })
        })
        .await
        .map_err(|_| server_error("report_worker_failed"))?
        .map_err(|e| {
            tracing::warn!(error=%e,"report export failed");
            server_error("report_export_failed")
        })
    }
    async fn finish(&self, id: &str, files: Option<Vec<File>>) {
        let mut jobs = self.entries().await;
        let incoming: usize = files.iter().flatten().map(|f| f.bytes.len()).sum();
        while jobs.values().map(Job::size).sum::<usize>() + incoming > CACHE_BYTES {
            let Some(old) = oldest(&jobs) else { break };
            jobs.remove(&old);
        }
        if let Some(j) = jobs.get_mut(id) {
            j.files = files;
            j.finished = Some(Instant::now());
            j.done.send_replace(true);
        }
    }
    async fn response(
        &self,
        id: &str,
        p: &Principal,
        wait: Duration,
    ) -> Result<Response, AdminError> {
        let mut done = {
            let jobs = self.entries().await;
            let j = jobs.get(id).filter(|j| j.owned_by(p)).ok_or_else(missing)?;
            if j.finished.is_some() {
                return Ok(j.response(id));
            }
            j.done.subscribe()
        };
        let _ = tokio::time::timeout(wait, done.changed()).await;
        let jobs = self.entries().await;
        Ok(jobs.get(id).ok_or_else(missing)?.response(id))
    }
}
fn saturated(jobs: &HashMap<String, Job>, p: &Principal) -> bool {
    let mut pending = jobs.values().filter(|j| j.finished.is_none());
    pending.clone().count() >= MAX_PENDING || pending.any(|j| j.owned_by(p))
}
fn oldest(jobs: &HashMap<String, Job>) -> Option<String> {
    jobs.iter()
        .filter_map(|(id, j)| Some((j.finished?, id)))
        .min()
        .map(|(_, id)| id.clone())
}

async fn matches(
    State(state): State<AppState>,
    Extension(pool): Extension<Arc<Pool>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    authorize(&state, &headers).await?;
    let req = Request::parse(&body, false)?;
    let slot = pool.read_slot()?;
    let (data, catalog) = req.load(&state).await?;
    let ids = tokio::task::spawn_blocking(move || {
        let _guard = slot;
        mini_rs_reports::matching_ids(data, catalog, &req.conditions)
    })
    .await
    .map_err(|_| server_error("production_report_filter_failed"))?;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({"order_ids":ids})),
    )
        .into_response())
}

async fn create(
    State(state): State<AppState>,
    Extension(pool): Extension<Arc<Pool>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AdminError> {
    let p = authorize(&state, &headers).await?;
    let req = Request::parse(&body, true)?;
    let revision = state.production_maps.snapshot_revision();
    let mut jobs = pool.entries().await;
    // Never reuse a different principal's file, even if the same filters apply.
    if let Some((id, j)) = jobs.iter().find(|(_, j)| {
        j.owned_by(&p)
            && j.author == p.display_name
            && j.request == req
            && j.revision == revision
            && j.finished
                .is_none_or(|t| j.files.is_some() && t.elapsed() < REUSE)
    }) {
        return Ok(j.response(id));
    }
    if saturated(&jobs, &p) {
        return Err(busy());
    }
    if jobs.len() >= MAX_JOBS {
        let old = oldest(&jobs).ok_or_else(busy)?;
        jobs.remove(&old);
    }
    let id = format!("{:032x}", rand::random::<u128>());
    jobs.insert(
        id.clone(),
        Job {
            owner: (p.role.clone(), p.ref_.clone(), p.phone.clone()),
            author: p.display_name.clone(),
            request: req.clone(),
            revision,
            finished: None,
            done: watch::channel(false).0,
            files: None,
        },
    );
    drop(jobs);
    let worker = pool.clone();
    let token = id.clone();
    let author = p.display_name.clone();
    tokio::spawn(async move {
        let files = worker.run(state, req, author).await;
        worker.finish(&token, files.ok()).await;
        // Release file buffers even when no subsequent requests arrive.
        let weak = Arc::downgrade(&worker);
        drop(worker);
        tokio::time::sleep(RETENTION).await;
        if let Some(pool) = weak.upgrade() {
            pool.jobs.lock().await.remove(&token);
        }
    });
    pool.response(&id, &p, Duration::from_millis(300)).await
}

async fn status(
    State(state): State<AppState>,
    Extension(pool): Extension<Arc<Pool>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, AdminError> {
    let p = authorize(&state, &headers).await?;
    pool.response(&id, &p, Duration::from_secs(2)).await
}

async fn download(
    State(state): State<AppState>,
    Extension(pool): Extension<Arc<Pool>>,
    headers: HeaderMap,
    Path((id, index)): Path<(String, usize)>,
) -> Result<Response, AdminError> {
    let p = authorize(&state, &headers).await?;
    let jobs = pool.entries().await;
    let file = jobs
        .get(&id)
        .filter(|j| j.owned_by(&p))
        .and_then(|j| j.files.as_ref())
        .and_then(|v| v.get(index))
        .ok_or_else(missing)?;
    let disposition = format!(
        "attachment; filename*=UTF-8''{}",
        urlencoding::encode(&file.name)
    );
    Ok((
        [
            (header::CONTENT_TYPE, file.mime),
            (header::CACHE_CONTROL, "private, no-store"),
            (header::CONTENT_DISPOSITION, disposition.as_str()),
        ],
        file.bytes.clone(),
    )
        .into_response())
}

#[cfg(test)]
mod output_stats_export_limits {
    use super::*;

    #[tokio::test]
    async fn busy_owners_queue_capacity_and_expiry() {
        let pool = Pool {
            jobs: Mutex::new(HashMap::new()),
            render: Semaphore::new(1),
            reads: Arc::new(Semaphore::new(1)),
        };
        let reader = pool.read_slot().ok().unwrap();
        assert!(pool.read_slot().is_err());
        assert!(pool.render.try_acquire().is_ok());
        drop(reader);
        let p = Principal {
            role: PrincipalRole::Admin,
            ref_: "0".into(),
            display_name: String::new(),
            legal_name: String::new(),
            phone: String::new(),
            avatar_url: String::new(),
        };
        let mut jobs = pool.entries().await;
        for i in 0..MAX_PENDING {
            jobs.insert(
                i.to_string(),
                Job {
                    owner: (p.role.clone(), i.to_string(), String::new()),
                    author: String::new(),
                    request: serde_json::from_value(
                        json!({"from":"2026-10-13","to":"2026-10-13","format":"CSV"}),
                    )
                    .unwrap(),
                    revision: 1,
                    finished: None,
                    done: watch::channel(false).0,
                    files: None,
                },
            );
        }
        let other = Principal {
            ref_: "outside".into(),
            ..p.clone()
        };
        assert!(saturated(&jobs, &other));
        jobs.get_mut("1").unwrap().finished = Some(Instant::now() - RETENTION);
        drop(jobs);
        let jobs = pool.entries().await;
        assert!(!jobs.contains_key("1"));
        assert!(saturated(&jobs, &p));
        assert!(!saturated(&jobs, &other));
    }
}
