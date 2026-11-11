use crate::*;
pub async fn guards(
    State(db): State<PgPool>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<Search>,
) -> Result<Value> {
    auth::user(&db, &headers).await?;
    q.validate()?;
    let rows = sqlx::query("SELECT id,name,city,shift,experience,available FROM guards WHERE id>$1 AND ($2='' OR strpos(lower(city),lower($2))>0) AND ($3='' OR shift=$3) AND ($4::boolean IS NULL OR available=$4) ORDER BY id LIMIT $5")
        .bind(q.after).bind(q.city.trim()).bind(&q.shift).bind(q.available).bind(q.limit)
        .fetch_all(&db)
        .await
        .map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"name":r.get::<String,_>("name"),"city":r.get::<String,_>("city"),"shift":r.get::<String,_>("shift"),"experience":r.get::<i32,_>("experience"),"available":r.get::<bool,_>("available")})).collect())))
}
pub async fn jobs(
    State(db): State<PgPool>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<Search>,
) -> Result<Value> {
    auth::user(&db, &headers).await?;
    q.validate()?;
    let rows = sqlx::query("SELECT * FROM jobs WHERE id>$1 AND ($2='' OR strpos(lower(city),lower($2))>0) AND ($3='' OR shift=$3) ORDER BY id LIMIT $4")
        .bind(q.after).bind(q.city.trim()).bind(&q.shift).bind(q.limit)
        .fetch_all(&db)
        .await
        .map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"title":r.get::<String,_>("title"),"city":r.get::<String,_>("city"),"shift":r.get::<String,_>("shift"),"salary":r.get::<i32,_>("salary")})).collect())))
}
#[derive(Deserialize)]
pub struct Job {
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
pub async fn create_job(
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
pub struct Application {
    job_id: i64,
}
pub async fn apply(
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
pub async fn applications(
    State(db): State<PgPool>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<Search>,
) -> Result<Value> {
    let (uid, _) = auth::user(&db, &headers).await?;
    q.validate()?;
    let rows=sqlx::query("SELECT a.id,g.name,j.title,a.status,a.version FROM applications a JOIN guards g ON g.id=a.guard_id JOIN jobs j ON j.id=a.job_id WHERE (g.user_id=$1 OR j.company_id=$1) AND a.id>$2 ORDER BY a.id LIMIT $3").bind(uid).bind(q.after).bind(q.limit).fetch_all(&db).await.map_err(error)?;
    Ok(Json(Value::Array(rows.iter().map(|r|json!({"id":r.get::<i64,_>("id"),"name":r.get::<String,_>("name"),"title":r.get::<String,_>("title"),"status":r.get::<String,_>("status"),"version":r.get::<i32,_>("version")})).collect())))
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

#[derive(Deserialize)]
#[serde(default)]
pub struct Search {
    after: i64,
    limit: i64,
    city: String,
    shift: String,
    available: Option<bool>,
}
impl Default for Search {
    fn default() -> Self {
        Self {
            after: 0,
            limit: 20,
            city: String::new(),
            shift: String::new(),
            available: None,
        }
    }
}
impl Search {
    fn validate(&self) -> std::result::Result<(), (StatusCode, Json<Value>)> {
        if self.after < 0
            || !(1..=100).contains(&self.limit)
            || self.city.len() > 100
            || !["", "Día", "Noche"].contains(&self.shift.as_str())
        {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"Filtros o paginación inválidos"})),
            ));
        }
        Ok(())
    }
}
