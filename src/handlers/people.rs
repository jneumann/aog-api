use actix_web::{get, post, web, HttpResponse, Responder, Error};
use actix_web::error::ErrorInternalServerError;
use crate::models::CreatePersonRequest;
use crate::models::db::Person;
use crate::auth::Claims;
use crate::db::{DbPool};
use crate::schema::people;
use diesel::prelude::*;

#[post("/people")]
pub async fn create_person(
    claims: Claims,
    req: web::Json<CreatePersonRequest>,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let (id, name) = web::block(move || {
        let mut conn = pool.get()?;

        let row: (i64, String) = diesel::insert_into(people::table)
            .values((
                people::owner_id.eq(claims.id),
                people::name.eq(&req.name),
            ))
            .returning((people::id, people::name))
            .get_result(&mut conn)?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(row)
    })
    .await?
    .map_err(|_| ErrorInternalServerError("DB Error"))?;

    Ok(HttpResponse::Created().json(serde_json::json!({ "id": id, "name": name })))
}

#[get("/people")]
pub async fn get_people(claims: Claims, pool: web::Data<DbPool>) -> Result<impl Responder, Error> {
    let people = web::block(move || {
        let mut conn = pool.get()?;

        let people = people::table
            .filter(people::owner_id.eq(claims.id))
            .select(Person::as_select())
            .load(&mut conn)?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(people)
    })
    .await?
    .map_err(|_| ErrorInternalServerError("DB Error"))?;

    Ok(HttpResponse::Ok().json(people))
}