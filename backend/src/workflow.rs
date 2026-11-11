use crate::*;
use axum::extract::Path;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    status: String,
    version: i32,
}
fn allowed(role: &str, from: &str, to: &str) -> bool {
    if role == "guard" {
        return to == "Retirada"
            && ["Interés confirmado", "Entrevista", "Documentación"].contains(&from);
    }
    role == "company"
        && matches!(
            (from, to),
            ("Interés confirmado", "Entrevista")
                | ("Interés confirmado", "Rechazada")
                | ("Entrevista", "Documentación")
                | ("Entrevista", "Rechazada")
                | ("Documentación", "Rechazada")
        )
}
pub async fn transition(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(input): Json<Transition>,
) -> Result<Value> {
    let (uid, role) = auth::user(&db, &headers).await?;
    let mut tx = db.begin().await.map_err(error)?;
    let row=sqlx::query("SELECT a.status,a.version FROM applications a JOIN guards g ON g.id=a.guard_id JOIN jobs j ON j.id=a.job_id WHERE a.id=$1 AND (($3='guard' AND g.user_id=$2) OR ($3='company' AND j.company_id=$2)) FOR UPDATE OF a")
        .bind(id).bind(uid).bind(&role).fetch_optional(&mut *tx).await.map_err(error)?
        .ok_or((StatusCode::NOT_FOUND,Json(json!({"error":"Proceso no encontrado"}))))?;
    let previous: String = row.get("status");
    if row.get::<i32, _>("version") != input.version {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({"error":"El proceso cambió; actualiza antes de continuar"})),
        ));
    }
    if !allowed(&role, &previous, &input.status) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Transición no permitida"})),
        ));
    }
    sqlx::query("UPDATE applications SET status=$1,version=version+1 WHERE id=$2")
        .bind(&input.status)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(error)?;
    sqlx::query("INSERT INTO application_events(application_id,actor_id,previous_status,next_status) VALUES($1,$2,$3,$4)")
        .bind(id).bind(uid).bind(previous).bind(&input.status).execute(&mut *tx).await.map_err(error)?;
    tx.commit().await.map_err(error)?;
    Ok(Json(json!({"ok":true,"version":input.version+1})))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actors_and_terminal_states() {
        assert!(allowed("company", "Interés confirmado", "Entrevista"));
        assert!(!allowed("guard", "Interés confirmado", "Entrevista"));
        assert!(allowed("guard", "Documentación", "Retirada"));
        assert!(!allowed("company", "Rechazada", "Entrevista"));
        assert!(!allowed("company", "Documentación", "Contratado"));
    }
}
