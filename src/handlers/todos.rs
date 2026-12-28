use actix_web::{delete, get, post, put, web, HttpResponse, Responder, Error};
use actix_web::error::ErrorInternalServerError;
use sqlx::{Pool, Sqlite};
use crate::models::{ CreateTodoRequest, UpdateTodoRequest };
use crate::models::db::{Todo};
use crate::db::{DbPool};
use crate::auth::Claims;
use crate::schema::todos;
use crate::schema::todos::table;
use diesel::prelude::*;
use diesel::r2d2::PoolError;
use diesel::result::{DatabaseErrorKind, Error as DieselError};

#[get("/")]
pub async fn get_todos(
    claims: Claims,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let todos = web::block(move || {
        let mut conn = pool.get()?;

        let todos = table
            .filter(todos::owner_id.eq(claims.id))
            .select(Todo::as_select())
            .load(&mut conn)?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(todos)
    })
    .await?
    .map_err(|e| {
        eprintln!("DB Error: {:?}", e);
        ErrorInternalServerError("Database error")
    })?;

    Ok(HttpResponse::Ok().json(todos))
}

#[post("/")]
pub async fn create_todo(
    claims: Claims,
    req: web::Json<CreateTodoRequest>,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, Error> {
    let new_todo = web::block(move || {
        let mut conn = pool.get()?;

        let todo = diesel::insert_into(table)
            .values((
                todos::owner_id.eq(claims.id),
                todos::title.eq(&req.title),
            ))
            .returning(crate::models::db::Todo::as_returning())
            .get_result(&mut conn)?;

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(todo)
    })
    .await?
    .map_err(|_| ErrorInternalServerError("Failed to save todo"))?;

    Ok(HttpResponse::Created().json(new_todo))
}

#[put("/{id}")]
pub async fn update_todo(
    claims: Claims,
    path: web::Path<i64>,
    req: web::Json<UpdateTodoRequest>,
    pool: web::Data<DbPool>,
) -> impl Responder {
    let todo_id = path.into_inner();

    let result = web::block(move || {
        let mut conn = pool.get()?;

        // Matching on owner_id checks ownership in the same query
        let target = table
            .filter(todos::id.eq(todo_id))
            .filter(todos::owner_id.eq(claims.id));

        Ok::<_, PoolError>(
            diesel::update(target)
                .set((
                    req.title.as_ref().map(|title| todos::title.eq(title)),
                    req.completed.map(|done| todos::completed.eq(done)),
                    // No-op, so an empty request doesn't fail with "no changes"
                    todos::owner_id.eq(claims.id),
                ))
                .execute(&mut conn),
        )
    })
    .await;

    match result {
        Ok(Ok(Ok(rows))) if rows > 0 => HttpResponse::Ok().body("Updated"),
        Ok(Ok(Ok(_))) => HttpResponse::NotFound().body("Todo not found or unauthorized"),
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[delete("/{id}")]
pub async fn delete_todo(
    claims: Claims,
    path: web::Path<i64>,
    pool: web::Data<DbPool>,
) -> impl Responder {
    let todo_id = path.into_inner();

    let result = web::block(move || {
        let mut conn = pool.get()?;

        Ok::<_, PoolError>(
            diesel::delete(
                  table
                    .filter(todos::id.eq(todo_id))
                    .filter(todos::owner_id.eq(claims.id)),
            )
            .execute(&mut conn),
        )
    })
    .await;

    match result {
        Ok(Ok(Ok(rows))) if rows > 0 => HttpResponse::NoContent().finish(),
        Ok(Ok(Ok(_))) => HttpResponse::NotFound().body("Todo not found or unauthorized"),
        _ => HttpResponse::InternalServerError().finish(),
    }
}