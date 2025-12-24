use actix_web::{get, post, web, HttpResponse, Responder, Error};
use sqlx::{Pool, Sqlite};
use crate::models::{Person, CreatePersonRequest};
use crate::auth::Claims;

#[post("/people")]
pub async fn create_person(
    claims: Claims,
    req: web::Json<CreatePersonRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    let res = sqlx::query("INSERT INTO people (owner_id, name) VALUES (?, ?)")
        .bind(claims.id)
        .bind(&req.name)
        .execute(pool.get_ref())
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("DB Error"))?;

    Ok(HttpResponse::Created().json(serde_json::json!({ "id": res.last_insert_rowid(), "name": req.name })))
}

#[get("/people")]
pub async fn get_people(claims: Claims, pool: web::Data<Pool<Sqlite>>) -> Result<impl Responder, Error> {
    let people = sqlx::query_as::<_, Person>("SELECT * FROM people WHERE owner_id = ?")
        .bind(claims.id)
        .fetch_all(pool.get_ref())
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("DB Error"))?;

    Ok(HttpResponse::Ok().json(people))
}