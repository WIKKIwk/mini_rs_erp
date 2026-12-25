use super::director::require_director;
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::NaiveDate;

type Reply = Result<Json<Value>, ApiError>;

async fn authorize_people(
    state: &AppState,
    headers: &HeaderMap,
    write: bool,
) -> Result<String, ApiError> {
    let token = super::super::auth::bearer_token(headers).unwrap_or_default();
    let user = state.sessions.get(&token).await.map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"unauthorized"})),
        )
    })?;
    let capability = match user.role {
        PrincipalRole::Hr => Capability::HrAccess,
        PrincipalRole::Director if !write => Capability::DirectorAccess,
        _ => return Err(error(PreparationError::Forbidden)),
    };
    if !state
        .admin
        .principal_has_capability(&user, capability)
        .await
    {
        return Err(error(PreparationError::Forbidden));
    }
    Ok(user.ref_)
}

fn invalid() -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"error":"Ma’lumotlarni tekshiring"})),
    )
}

fn valid_area(area: &str) -> bool {
    matches!(area, "qadoq" | "pe" | "cpp" | "other" | "shared")
}

fn today() -> NaiveDate {
    let now = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
    now.with_timezone(&chrono_tz::Asia::Tashkent).date_naive()
}

#[derive(Deserialize)]
pub struct Period {
    days: Option<i32>,
    #[serde(default)]
    staff: bool,
}
impl Period {
    fn days(&self) -> Result<i32, ApiError> {
        let days = self.days.unwrap_or(30);
        if !matches!(days, 7 | 14 | 30 | 60 | 90) {
            return Err(invalid());
        }
        Ok(days)
    }
}

pub async fn staff(State(s): State<AppState>, h: HeaderMap) -> Reply {
    authorize_people(&s, &h, false).await?;
    store(&s)?.staff_cards().await.map(Json).map_err(error)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    id: String,
    role: String,
    revision: i64,
    name: String,
    birth_date: String,
    department: String,
    position: String,
    area: String,
    photo: String,
    present: Option<bool>,
    work_date: String,
}

pub async fn save_card(State(s): State<AppState>, h: HeaderMap, Json(c): Json<Card>) -> Reply {
    let editor = authorize_people(&s, &h, true).await?;
    if c.id.is_empty()
        || c.name.trim().is_empty()
        || c.revision < 0
        || [&c.name, &c.department, &c.position]
            .iter()
            .any(|v| v.chars().count() > 160)
        || (!valid_area(&c.area) && !store(&s)?.active_section(&c.area).await.map_err(error)?)
        || c.work_date != today().to_string()
        || (!c.birth_date.is_empty()
            && NaiveDate::parse_from_str(&c.birth_date, "%Y-%m-%d").map_or(true, |d| {
                d >= today() || d < NaiveDate::from_ymd_opt(1900, 1, 1).unwrap()
            }))
    {
        return Err(invalid());
    }
    if !c.photo.is_empty() {
        if c.photo.len() > 65536 {
            return Err(invalid());
        }
        let bytes = STANDARD.decode(&c.photo).map_err(|_| invalid())?;
        if !(bytes.starts_with(&[255, 216, 255]) || bytes.starts_with(b"\x89PNG\r\n\x1a\n")) {
            return Err(invalid());
        }
    }
    let data = json!({"name":c.name.trim(),"birth_date":c.birth_date,"department":c.department.trim(),
        "position":c.position.trim(),"area":c.area,"photo":c.photo});
    let saved = store(&s)?
        .save_staff_card(
            &c.role,
            &c.id,
            c.revision,
            data,
            c.present,
            &editor,
            &c.work_date,
        )
        .await
        .map_err(error)?;
    if !saved {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({"error":"Kartani yangidan oching"})),
        ));
    }
    Ok(Json(json!({"saved":true})))
}

#[derive(Deserialize)]
pub struct Incident {
    id: String,
    occurred_at: String,
    area: String,
    place: String,
    description: String,
    action: String,
}

pub async fn record_incident(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(i): Json<Incident>,
) -> Reply {
    let editor = authorize_people(&s, &h, true).await?;
    let date = chrono::DateTime::parse_from_rfc3339(&i.occurred_at).map_err(|_| invalid())?;
    if date.timestamp() < 0
        || date > chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
        || (!valid_area(&i.area) && !store(&s)?.active_section(&i.area).await.map_err(error)?)
        || !(12..=96).contains(&i.id.len())
        || i.place.trim().is_empty()
        || i.description.trim().is_empty()
        || i.place.len() > 300
        || i.description.len() > 4096
        || i.action.len() > 4096
    {
        return Err(invalid());
    }
    let row = json!({"id":i.id,"occurred_at":i.occurred_at,"area":i.area,"place":i.place.trim(),
        "description":i.description.trim(),"action":i.action.trim(),"editor":editor});
    if !store(&s)?.insert_incident(row).await.map_err(error)? {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({"error":"Hodisa ID band"})),
        ));
    }
    Ok(Json(json!({"saved":true})))
}

pub async fn incidents(State(s): State<AppState>, h: HeaderMap, Query(q): Query<Period>) -> Reply {
    authorize_people(&s, &h, false).await?;
    let days = q.days()?;
    store(&s)?
        .people_incidents(days)
        .await
        .map(Json)
        .map_err(error)
}

pub async fn metrics(State(s): State<AppState>, h: HeaderMap, Query(q): Query<Period>) -> Reply {
    require_director(&s, &h).await?;
    let days = q.days()?;
    store(&s)?
        .director_metrics(days, q.staff)
        .await
        .map(Json)
        .map_err(error)
}

pub async fn molds(State(s): State<AppState>, h: HeaderMap) -> Reply {
    require_director(&s, &h).await?;
    store(&s)?.director_molds().await.map(Json).map_err(error)
}
