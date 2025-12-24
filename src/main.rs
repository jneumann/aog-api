mod db;
mod models;
mod auth;
mod handlers;

use actix_web::{web, App, HttpServer};
use sqlx::sqlite::SqlitePoolOptions;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    let database_url = "sqlite://sqlite.db".to_string();

    // Ensure the file exists for SQLite
    if !std::path::Path::new("sqlite.db").exists() {
        std::fs::File::create("sqlite.db")?;
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to DB");

    // Initialize tables
    db::init_db(&pool).await.expect("Failed to initialize database");

    println!("🚀 Server started successfully at http://127.0.0.1:7878");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            // Public routes
            .service(handlers::auth::register)
            .service(handlers::auth::login)
            // Protected routes
            .service(
                web::scope("/api")
                    .service(handlers::todos::get_todos)
                    .service(handlers::todos::create_todo)
                    .service(handlers::todos::update_todo)
                    .service(handlers::todos::delete_todo)
                    .service(handlers::people::get_people)
                    .service(handlers::people::create_person)
                    .service(handlers::grievances::create_grievance)
                    .service(handlers::grievances::get_all_grievances)
                    .service(handlers::grievances::get_grievances_by_person)
            )
    })
    .bind(("127.0.0.1", 7878))?
    .run()
    .await
}