use actix_web::{get, post, web, HttpResponse, Responder, Error};
use sqlx::{Pool, Sqlite};
use crate::models::{Grievance, CreateGrievanceRequest, Person}; // Add Person here
use crate::auth::Claims;
use serde::Serialize;

#[post("/grievances")]
pub async fn create_grievance(
    claims: Claims,
    req: web::Json<CreateGrievanceRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    let mut tx = pool.begin().await.map_err(|_| actix_web::error::ErrorInternalServerError("Tx Error"))?;

    // 1. Insert the Grievance
    let res = sqlx::query("INSERT INTO grievances (owner_id, title, description) VALUES (?, ?, ?)")
        .bind(claims.id)
        .bind(&req.title)
        .bind(&req.description)
        .execute(&mut *tx)
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("Failed to create grievance"))?;

    let grievance_id = res.last_insert_rowid();

    // 2. Link People in the Junction Table
    for person_id in &req.person_ids {
        // We verify the person belongs to the user before linking
        sqlx::query("INSERT INTO grievance_people (grievance_id, person_id) 
                     SELECT ?, id FROM people WHERE id = ? AND owner_id = ?")
            .bind(grievance_id)
            .bind(person_id)
            .bind(claims.id)
            .execute(&mut *tx)
            .await
            .map_err(|_| actix_web::error::ErrorInternalServerError("Failed to link person"))?;
    }

    tx.commit().await.map_err(|_| actix_web::error::ErrorInternalServerError("Commit Error"))?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "id": grievance_id })))
}

#[get("/grievances/filter/{person_id}")]
pub async fn get_grievances_by_person(
    claims: Claims,
    path: web::Path<i64>,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    let person_id = path.into_inner();

    // Join through the junction table to find grievances for a specific person
    let grievances = sqlx::query_as::<_, Grievance>(
        "SELECT g.* FROM grievances g
         JOIN grievance_people gp ON g.id = gp.grievance_id
         WHERE gp.person_id = ? AND g.owner_id = ?"
    )
    .bind(person_id)
    .bind(claims.id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| actix_web::error::ErrorInternalServerError("Query Error"))?;

    Ok(HttpResponse::Ok().json(grievances))
}

#[derive(Serialize)]
pub struct GrievanceWithPeople {
    #[serde(flatten)]
    pub grievance: Grievance,
    pub associated_people: Vec<String>,
}

#[get("/grievances")]
pub async fn get_all_grievances(
    claims: Claims,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    // We use a manual string query here to avoid the compile-time check
    let rows = sqlx::query(
        r#"
        SELECT g.id, g.title, g.description, g.completed, g.created_at, g.updated_at, 
               GROUP_CONCAT(p.name, ', ') as people_names
        FROM grievances g
        LEFT JOIN grievance_people gp ON g.id = gp.grievance_id
        LEFT JOIN people p ON gp.person_id = p.id
        WHERE g.owner_id = ?
        GROUP BY g.id
        "#
    )
    .bind(claims.id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|e| {
        eprintln!("Database Error: {:?}", e);
        actix_web::error::ErrorInternalServerError("DB Error")
    })?;

    // Map the manual rows to JSON
    let result: Vec<serde_json::Value> = rows.into_iter().map(|row| {
        use sqlx::Row;
        let names: Option<String> = row.get("people_names");
        
        serde_json::json!({
            "id": row.get::<i64, _>("id"),
            "title": row.get::<String, _>("title"),
            "description": row.get::<String, _>("description"),
            "completed": row.get::<bool, _>("completed"),
            "created_at": row.get::<chrono::NaiveDateTime, _>("created_at"),
            "updated_at": row.get::<chrono::NaiveDateTime, _>("updated_at"),
            "people": names.unwrap_or_default()
                .split(", ")
                .filter(|s| !s.is_empty())
                .collect::<Vec<&str>>()
        })
    }).collect();

    Ok(HttpResponse::Ok().json(result))
}