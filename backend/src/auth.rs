use crate::*;
use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
};
use rand::RngCore;
use sha2::{Digest, Sha256};
// Bound memory-heavy Argon2 work independently of Tokio's blocking thread pool.
static PASSWORD_WORK: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);
fn password_permit() -> std::result::Result<tokio::sync::SemaphorePermit<'static>, Failure> {
    PASSWORD_WORK.try_acquire().map_err(|_| {
        (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error":"Demasiados intentos simultáneos; vuelve a intentar"})),
        )
    })
}
type Failure = (StatusCode, Json<Value>);
pub fn denied() -> Failure {
    (
        StatusCode::FORBIDDEN,
        Json(json!({"error":"Acción no permitida para tu rol"})),
    )
}
fn unauthorized() -> Failure {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"error":"Sesión inválida o credenciales incorrectas"})),
    )
}
fn token(headers: &HeaderMap) -> std::result::Result<String, Failure> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|v| v.len() == 64)
        .map(|v| hex::encode(Sha256::digest(v.as_bytes())))
        .ok_or_else(unauthorized)
}
pub async fn user(db: &PgPool, h: &HeaderMap) -> std::result::Result<(i64, String), Failure> {
    let row=sqlx::query("SELECT u.id,u.role FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=$1 AND s.expires_at>NOW()").bind(token(h)?).fetch_optional(db).await.map_err(error)?.ok_or_else(unauthorized)?;
    Ok((row.get("id"), row.get("role")))
}
#[derive(Deserialize)]
pub struct Credentials {
    email: String,
    password: String,
}
#[derive(Deserialize)]
pub struct Registration {
    email: String,
    password: String,
    role: String,
    name: String,
    city: String,
}
fn normalize(email: &str) -> String {
    email.trim().to_lowercase()
}
fn valid_credentials(email: &str, password: &str) -> bool {
    email.len() <= 254
        && email.contains('@')
        && !email.contains(char::is_whitespace)
        && (12..=128).contains(&password.len())
}
async fn session(db: &PgPool, id: i64, role: &str) -> Result<Value> {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let token = hex::encode(bytes);
    sqlx::query("INSERT INTO sessions(token_hash,user_id) VALUES($1,$2)")
        .bind(hex::encode(Sha256::digest(token.as_bytes())))
        .bind(id)
        .execute(db)
        .await
        .map_err(error)?;
    Ok(Json(json!({"token":token,"role":role,"user_id":id})))
}
pub async fn register(State(db): State<PgPool>, Json(r): Json<Registration>) -> Result<Value> {
    let email = normalize(&r.email);
    if !valid_credentials(&email, &r.password)
        || !["guard", "company"].contains(&r.role.as_str())
        || r.name.trim().is_empty()
        || r.name.len() > 120
        || r.city.trim().is_empty()
        || r.city.len() > 100
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Completa los campos; contraseña de 12 a 128 caracteres"})),
        ));
    }
    let permit = password_permit()?;
    let hash = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        Argon2::default()
            .hash_password(r.password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|h| h.to_string())
    })
    .await
    .map_err(|_| unauthorized())?
    .map_err(|_| unauthorized())?;
    let mut tx = db.begin().await.map_err(error)?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO users(email,password_hash,role,name,city) VALUES($1,$2,$3,$4,$5) RETURNING id",
    )
    .bind(email)
    .bind(hash)
    .bind(&r.role)
    .bind(r.name.trim())
    .bind(r.city.trim())
    .fetch_one(&mut *tx)
    .await
    .map_err(error)?;
    if r.role == "guard" {
        sqlx::query(
            "INSERT INTO guards(name,city,shift,experience,user_id) VALUES($1,$2,'Día',0,$3)",
        )
        .bind(r.name.trim())
        .bind(r.city.trim())
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(error)?;
    }
    tx.commit().await.map_err(error)?;
    session(&db, id, &r.role).await
}
pub async fn login(State(db): State<PgPool>, Json(c): Json<Credentials>) -> Result<Value> {
    if !valid_credentials(&normalize(&c.email), &c.password) {
        return Err(unauthorized());
    }
    let row = sqlx::query("SELECT id,role,password_hash FROM users WHERE email=$1")
        .bind(normalize(&c.email))
        .fetch_optional(&db)
        .await
        .map_err(error)?
        .ok_or_else(unauthorized)?;
    let hash: String = row.get("password_hash");
    let permit = password_permit()?;
    let ok = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        PasswordHash::new(&hash)
            .map(|h| {
                Argon2::default()
                    .verify_password(c.password.as_bytes(), &h)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false);
    if !ok {
        return Err(unauthorized());
    }
    session(&db, row.get("id"), &row.get::<String, _>("role")).await
}
pub async fn logout(State(db): State<PgPool>, headers: HeaderMap) -> Result<Value> {
    sqlx::query("DELETE FROM sessions WHERE token_hash=$1")
        .bind(token(&headers)?)
        .execute(&db)
        .await
        .map_err(error)?;
    Ok(Json(json!({"ok":true})))
}
