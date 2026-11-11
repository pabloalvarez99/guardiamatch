mod auth;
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
async fn guards(State(db): State<PgPool>, headers: HeaderMap) -> Result<Value> {
    auth::user(&db, &headers).await?;
    let rows = sqlx::query("SELECT id,name,city,shift,experience FROM guards ORDER BY id")
        .fetch_all(&db)
        .await
        .map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"name":r.get::<String,_>("name"),"city":r.get::<String,_>("city"),"shift":r.get::<String,_>("shift"),"experience":r.get::<i32,_>("experience")})).collect())))
}
async fn jobs(State(db): State<PgPool>, headers: HeaderMap) -> Result<Value> {
    auth::user(&db, &headers).await?;
    let rows = sqlx::query("SELECT * FROM jobs ORDER BY id DESC")
        .fetch_all(&db)
        .await
        .map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"title":r.get::<String,_>("title"),"city":r.get::<String,_>("city"),"shift":r.get::<String,_>("shift"),"salary":r.get::<i32,_>("salary")})).collect())))
}
#[derive(Deserialize)]
struct Job {
    title: String,
    city: String,
    shift: String,
    salary: i32,
}
fn valid(j: &Job) -> bool {
    !j.title.trim().is_empty()
        && j.title.len() <= 150
        && !j.city.trim().is_empty()
        && j.city.len() <= 100
        && ["Día", "Noche"].contains(&j.shift.as_str())
        && j.salary > 0
}
async fn create_job(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Json(j): Json<Job>,
) -> Result<Value> {
    let (uid, role) = auth::user(&db, &headers).await?;
    if role != "company" {
        return Err(auth::denied());
    }
    if !valid(&j) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Revisa cargo, ciudad, turno y sueldo"})),
        ));
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO jobs(title,city,shift,salary,company_id) VALUES($1,$2,$3,$4,$5) RETURNING id",
    )
    .bind(j.title.trim())
    .bind(j.city.trim())
    .bind(j.shift)
    .bind(j.salary)
    .bind(uid)
    .fetch_one(&db)
    .await
    .map_err(error)?;
    Ok(Json(json!({"id":id})))
}
#[derive(Deserialize)]
struct Application {
    job_id: i64,
}
async fn apply(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Json(a): Json<Application>,
) -> Result<Value> {
    let (uid, role) = auth::user(&db, &headers).await?;
    if role != "guard" {
        return Err(auth::denied());
    }
    let gid: i64 = sqlx::query_scalar("SELECT id FROM guards WHERE user_id=$1")
        .bind(uid)
        .fetch_one(&db)
        .await
        .map_err(error)?;
    let id: i64 =
        sqlx::query_scalar("INSERT INTO applications(guard_id,job_id) VALUES($1,$2) RETURNING id")
            .bind(gid)
            .bind(a.job_id)
            .fetch_one(&db)
            .await
            .map_err(error)?;
    Ok(Json(json!({"id":id})))
}
async fn applications(State(db): State<PgPool>, headers: HeaderMap) -> Result<Value> {
    let (uid, _) = auth::user(&db, &headers).await?;
    let rows=sqlx::query("SELECT a.id,g.name,j.title,a.status FROM applications a JOIN guards g ON g.id=a.guard_id JOIN jobs j ON j.id=a.job_id WHERE g.user_id=$1 OR j.company_id=$1 ORDER BY a.id DESC").bind(uid).fetch_all(&db).await.map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"name":r.get::<String,_>("name"),"title":r.get::<String,_>("title"),"status":r.get::<String,_>("status")})).collect())))
}
#[tokio::main]
async fn main() {
    let db = PgPool::connect(&std::env::var("DATABASE_URL").expect("DATABASE_URL required"))
        .await
        .expect("database connection");
    sqlx::migrate!().run(&db).await.expect("migrations");
    let app = Router::new()
        .route("/health", get(|| async { Json(json!({"status":"ok"})) }))
        .route("/v1/auth/register", axum::routing::post(auth::register))
        .route("/v1/auth/login", axum::routing::post(auth::login))
        .route("/v1/auth/logout", axum::routing::post(auth::logout))
        .route("/v1/guards", get(guards))
        .route("/v1/jobs", get(jobs).post(create_job))
        .route("/v1/applications", get(applications).post(apply))
        .with_state(db);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    println!("GuardiaMatch development API: http://127.0.0.1:8080");
    axum::serve(listener, app).await.unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_jobs() {
        let mut j = Job {
            title: "Guardia".into(),
            city: "Calama".into(),
            shift: "Día".into(),
            salary: 800000,
        };
        assert!(valid(&j));
        j.salary = 0;
        assert!(!valid(&j));
        j.salary = 1;
        j.title = " ".into();
        assert!(!valid(&j));
    }
}
