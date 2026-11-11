use crate::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileInput {
    name: String,
    city: String,
    shift: String,
    experience: i32,
    available: bool,
    bio: String,
}
pub async fn get_profile(State(db): State<PgPool>, headers: HeaderMap) -> Result<Value> {
    let (uid, role) = auth::user(&db, &headers).await?;
    if role != "guard" {
        return Err(auth::denied());
    }
    let r = sqlx::query(
        "SELECT id,name,city,shift,experience,available,bio FROM guards WHERE user_id=$1",
    )
    .bind(uid)
    .fetch_one(&db)
    .await
    .map_err(error)?;
    Ok(Json(
        json!({"id":r.get::<i64,_>("id"),"name":r.get::<String,_>("name"),"city":r.get::<String,_>("city"),"shift":r.get::<String,_>("shift"),"experience":r.get::<i32,_>("experience"),"available":r.get::<bool,_>("available"),"bio":r.get::<String,_>("bio")}),
    ))
}
pub async fn update_profile(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Json(p): Json<ProfileInput>,
) -> Result<Value> {
    let (uid, role) = auth::user(&db, &headers).await?;
    if role != "guard" {
        return Err(auth::denied());
    }
    if p.name.trim().is_empty()
        || p.name.len() > 120
        || p.city.trim().is_empty()
        || p.city.len() > 100
        || !["Día", "Noche"].contains(&p.shift.as_str())
        || !(0..=70).contains(&p.experience)
        || p.bio.len() > 2000
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error":"Revisa nombre, ciudad, turno, experiencia (0–70) y descripción (máximo 2000 bytes)"}),
            ),
        ));
    }
    let mut tx = db.begin().await.map_err(error)?;
    sqlx::query("UPDATE guards SET name=$1,city=$2,shift=$3,experience=$4,available=$5,bio=$6 WHERE user_id=$7")
        .bind(p.name.trim()).bind(p.city.trim()).bind(p.shift).bind(p.experience).bind(p.available).bind(p.bio.trim()).bind(uid).execute(&mut *tx).await.map_err(error)?;
    sqlx::query("UPDATE users SET name=$1,city=$2 WHERE id=$3")
        .bind(p.name.trim())
        .bind(p.city.trim())
        .bind(uid)
        .execute(&mut *tx)
        .await
        .map_err(error)?;
    tx.commit().await.map_err(error)?;
    Ok(Json(json!({"ok":true})))
}
