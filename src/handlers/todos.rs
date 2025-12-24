use actix_web::{delete, get, post, put, web, HttpResponse, Responder, Error};
use sqlx::{Pool, Sqlite};
use crate::models::{Todo, CreateTodoRequest, UpdateTodoRequest};
use crate::auth::Claims;

#[get("/todos")]
pub async fn get_todos(
    claims: Claims,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    let todos = sqlx::query_as::<_, Todo>(
        "SELECT * FROM todos WHERE owner_id = ?"
    )
    .bind(claims.id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|e| {
        eprintln!("DB Error: {:?}", e);
        actix_web::error::ErrorInternalServerError("Database error")
    })?;

    Ok(HttpResponse::Ok().json(todos))
}

#[post("/todos")]
pub async fn create_todo(
    claims: Claims,
    req: web::Json<CreateTodoRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    let result = sqlx::query("INSERT INTO todos (owner_id, title) VALUES (?, ?)")
        .bind(claims.id)
        .bind(&req.title)
        .execute(pool.get_ref())
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("Failed to save todo"))?;

    let new_todo = sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = ?")
        .bind(result.last_insert_rowid())
        .fetch_one(pool.get_ref())
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("DB Error"))?;

    Ok(HttpResponse::Created().json(new_todo))
}

#[put("/todos/{id}")]
pub async fn update_todo(
    claims: Claims,
    path: web::Path<i64>,
    req: web::Json<UpdateTodoRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let todo_id = path.into_inner();

    // Check ownership and update in one query for safety
    let result = sqlx::query(
        "UPDATE todos SET title = COALESCE(?, title), completed = COALESCE(?, completed) 
         WHERE id = ? AND owner_id = ?"
    )
    .bind(&req.title)
    .bind(req.completed)
    .bind(todo_id)
    .bind(claims.id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::Ok().body("Updated"),
        Ok(_) => HttpResponse::NotFound().body("Todo not found or unauthorized"),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[delete("/todos/{id}")]
pub async fn delete_todo(
    claims: Claims,
    path: web::Path<i64>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let todo_id = path.into_inner();

    let result = sqlx::query("DELETE FROM todos WHERE id = ? AND owner_id = ?")
        .bind(todo_id)
        .bind(claims.id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::NoContent().finish(),
        Ok(_) => HttpResponse::NotFound().body("Todo not found or unauthorized"),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}