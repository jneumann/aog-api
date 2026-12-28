mod db;
mod models;
mod auth;
mod handlers;
mod schema;

use actix_web::{web, App, HttpServer};
use actix_web::middleware::{Logger};
use env_logger::Env;
#[macro_use]
extern crate dotenv_codegen;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    // Ensure the file exists for SQLite
    if !std::path::Path::new(dotenv!("DATABASE_URL")).exists() {
        std::fs::File::create(dotenv!("DATABASE_URL"))?;
    }

    let pool = db::create_pool(dotenv!("DATABASE_URL")).expect("FAILED TO OPEN DATABASE");
    db::init_db(&pool).expect("Failed to run migrations");

    println!("🚀 Server started successfully at http://127.0.0.1:7878");

    env_logger::init_from_env(Env::default().default_filter_or("info"));

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            // Public routes
            .service(handlers::auth::register)
            .service(handlers::auth::login)
            // Protected routes
            //.service(
            //    web::scope("/aog")
            //        .service(handlers::people::get_people)
            //        .service(handlers::people::create_person)
            //        .service(handlers::grievances::create_grievance)
            //        .service(handlers::grievances::get_all_grievances)
            //        .service(handlers::grievances::get_grievances_by_person)
            //)
            .service(
                web::scope("/todo")
                    .service(handlers::todos::get_todos)
                    .service(handlers::todos::create_todo)
                    .service(handlers::todos::update_todo)
                    .service(handlers::todos::delete_todo)
            )
    })
    .bind(("127.0.0.1", 7878))?
    .run()
    .await
}