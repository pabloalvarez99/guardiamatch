mod auth;
mod profile;
mod recruitment;
mod workflow;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
type Result<T> = std::result::Result<Json<T>, (StatusCode, Json<Value>)>;
fn error(e: sqlx::Error) -> (StatusCode, Json<Value>) {
    if let sqlx::Error::Database(ref d) = e {
        if d.is_unique_violation() {
            return (
                StatusCode::CONFLICT,
                Json(json!({"error":"El registro ya existe"})),
            );
        }
        if d.is_foreign_key_violation() {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"Perfil o vacante inexistente"})),
            );
        }
    }
    eprintln!("database: {e}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"Error de base de datos"})),
    )
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/health", get(|| async { Json(json!({"status":"ok"})) }))
        .route("/ready", get(ready))
        .route("/v1/auth/register", axum::routing::post(auth::register))
        .route("/v1/auth/login", axum::routing::post(auth::login))
        .route("/v1/auth/logout", axum::routing::post(auth::logout))
        .route(
            "/v1/profile",
            get(profile::get_profile).post(profile::update_profile),
        )
        .route(
            "/v1/applications/{id}/status",
            axum::routing::post(workflow::transition),
        )
        .route("/v1/guards", get(recruitment::guards))
        .route(
            "/v1/jobs",
            get(recruitment::jobs).post(recruitment::create_job),
        )
        .route(
            "/v1/applications",
            get(recruitment::applications).post(recruitment::apply),
        )
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024))
        .with_state(db)
}
async fn ready(State(db): State<PgPool>) -> Result<Value> {
    sqlx::query("SELECT 1").execute(&db).await.map_err(error)?;
    Ok(Json(json!({"status":"ready"})))
}
