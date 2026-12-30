use actix_web::{get, post, web, HttpResponse, Responder, Error};
use actix_web::error::ErrorInternalServerError;
use crate::models::CreateGrievanceRequest;
use crate::models::db::Grievance;
use crate::auth::Claims;
use crate::db::DbPool;
use crate::schema::{ grievance_people, grievances, people };
use diesel::prelude::*;
use diesel::sql_types::BigInt;
use std::collections::HashMap;

#[post("/grievances")]
pub async fn create_grievance(
    claims: Claims,
    req: web::Json<CreateGrievanceRequest>,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let grievance_id = web::block(move || {
        let mut conn = pool.get()?;

        let id = conn.transaction::<i64, diesel::result::Error, _>(|conn| {
            // 1. Insert the grievance
            let grievance_id: i64 = diesel::insert_into(grievances::table)
                .values((
                    grievances::owner_id.eq(claims.id),
                    grievances::title.eq(&req.title),
                    grievances::description.eq(&req.description),
                ))
                .returning(grievances::id)
                .get_result(conn)?;

            // 2. Link only the people that belong to this user
            for person_id in &req.person_ids {
                people::table
                    .filter(people::id.eq(person_id))
                    .filter(people::owner_id.eq(claims.id))
                    .select((grievance_id.into_sql::<BigInt>(), people::id))
                    .insert_into(grievance_people::table)
                    .into_columns((
                        grievance_people::grievance_id,
                        grievance_people::person_id,
                    ))
                    .execute(conn)?;
            }

            Ok(grievance_id)
        })?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(id)
    })
    .await?
    .map_err(|e| {
        eprintln!("DB Error: {e:?}");
        ErrorInternalServerError("Failed to create grievance")
    })?;

    Ok(HttpResponse::Created().json(serde_json::json!({ "id": grievance_id })))
}

#[get("/grievances/filter/{person_id}")]
pub async fn get_grievances_by_person(
    claims: Claims,
    path: web::Path<i64>,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let person_id = path.into_inner();

    let grievances = web::block(move || {
        let mut conn = pool.get()?;

        let rows = grievances::table
            .inner_join(grievance_people::table)
            .filter(grievance_people::person_id.eq(person_id))
            .filter(grievances::owner_id.eq(claims.id))
            .select(Grievance::as_select())
            .load(&mut conn)?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(rows)
    })
    .await?
    .map_err(|e| {
        eprintln!("DB Error: {e:?}");
        ErrorInternalServerError("Query Error")
    })?;

    Ok(HttpResponse::Ok().json(grievances))
}

#[get("/grievances")]
pub async fn get_all_grievances(
    claims: Claims,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let result = web::block(move || {
        let mut conn = pool.get()?;

        // One transaction, so both queries see the same data
        let (rows, links) = conn.transaction::<_, diesel::result::Error, _>(|conn| {
            let rows: Vec<Grievance> = grievances::table
                .filter(grievances::owner_id.eq(claims.id))
                .order(grievances::id)
                .select(Grievance::as_select())
                .load(conn)?;

            let links: Vec<(i64, String)> = grievance_people::table
                .inner_join(grievances::table)
                .inner_join(people::table)
                .filter(grievances::owner_id.eq(claims.id))
                .select((grievance_people::grievance_id, people::name))
                .load(conn)?;

            Ok((rows, links))
        })?;

        let mut names: HashMap<i64, Vec<String>> = HashMap::new();
        for (grievance_id, name) in links {
            names.entry(grievance_id).or_default().push(name);
        }

        let result: Vec<serde_json::Value> = rows
            .into_iter()
            .map(|g| {
                serde_json::json!({
                    "id": g.id,
                    "title": g.title,
                    "description": g.description,
                    "completed": g.completed,
                    "created_at": g.created_at,
                    "updated_at": g.updated_at,
                    "people": names.remove(&g.id).unwrap_or_default()
                })
            })
            .collect();

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(result)
    })
    .await?
    .map_err(|e| {
        eprintln!("Database Error: {e:?}");
        ErrorInternalServerError("DB Error")
    })?;

    Ok(HttpResponse::Ok().json(result))
}