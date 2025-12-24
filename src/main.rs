use actix_web::{
    delete, get, post, put, web, App, Error, FromRequest, HttpRequest,
    HttpResponse, HttpServer, Responder, http::header, error::ErrorUnauthorized
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use dotenv::dotenv;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePoolOptions, FromRow, Pool, Sqlite};
use std::future::{ready, Ready};

// --- CONSTANTS ---
const SECRET: &[u8] = b"my_super_secret_key_change_me_in_production";

// --- MODELS ---

// DB Model: User
#[derive(Serialize, FromRow)]
struct User {
    id: i64,
    username: String,
    password_hash: String,
}

// DB Model: Todo
#[derive(Serialize, FromRow)]
struct Todo {
    id: i64,
    owner_id: i64,
    title: String,
    completed: bool,
}

// API Requests
#[derive(Deserialize)]
struct AuthRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct CreateTodoRequest {
    title: String,
}

#[derive(Deserialize)]
struct UpdateTodoRequest {
    title: Option<String>,
    completed: Option<bool>,
}

// JWT Claims
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String, // Username
    id: i64,     // User ID (useful for database lookups)
    exp: usize,
}

// --- MIDDLEWARE: JWT EXTRACTOR ---

impl FromRequest for Claims {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut actix_web::dev::Payload) -> Self::Future {
        let auth_header = req.headers().get(header::AUTHORIZATION);

        if let Some(auth_val) = auth_header {
            if let Ok(auth_str) = auth_val.to_str() {
                if auth_str.starts_with("Bearer ") {
                    let token = auth_str.trim_start_matches("Bearer ");
                    let validation = Validation::new(Algorithm::HS256);
                    
                    match decode::<Claims>(
                        token,
                        &DecodingKey::from_secret(SECRET),
                        &validation,
                    ) {
                        Ok(token_data) => return ready(Ok(token_data.claims)),
                        Err(_) => return ready(Err(ErrorUnauthorized("Invalid token"))),
                    }
                }
            }
        }
        ready(Err(ErrorUnauthorized("No auth token provided")))
    }
}

// --- HANDLERS: AUTHENTICATION ---

#[post("/register")]
async fn register(
    req_body: web::Json<AuthRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    // 1. Hash the password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = match argon2.hash_password(req_body.password.as_bytes(), &salt) {
        Ok(hash) => hash.to_string(),
        Err(_) => return HttpResponse::InternalServerError().body("Password hashing failed"),
    };

    // 2. Insert user into DB
    // FIXED: Using sqlx::query (runtime check) instead of sqlx::query! (compile-time check)
    let query_result = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
        .bind(&req_body.username)
        .bind(&password_hash)
        .execute(pool.get_ref())
        .await;

    match query_result {
        Ok(_) => HttpResponse::Created().body("User registered successfully"),
        Err(sqlx::Error::Database(_)) => HttpResponse::Conflict().body("Username already taken"),
        Err(e) => {
            eprintln!("Registration Error: {:?}", e);
            HttpResponse::InternalServerError().body("Registration failed")
        },
    }
}

#[post("/login")]
async fn login(
    req_body: web::Json<AuthRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    // 1. Find user by username
    let user_result = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = ?"
    )
    .bind(&req_body.username)
    .fetch_optional(pool.get_ref())
    .await;

    if let Ok(Some(user)) = user_result {
        // 2. Verify Password
        let parsed_hash = match PasswordHash::new(&user.password_hash) {
            Ok(h) => h,
            Err(_) => return HttpResponse::InternalServerError().body("Invalid hash format in DB"),
        };

        if Argon2::default().verify_password(req_body.password.as_bytes(), &parsed_hash).is_ok() {
            // 3. Generate JWT
            let expiration = Utc::now()
                .checked_add_signed(Duration::hours(24))
                .expect("valid timestamp")
                .timestamp();

            let claims = Claims {
                sub: user.username,
                id: user.id,
                exp: expiration as usize,
            };

            let token = encode(
                &Header::default(),
                &claims,
                &EncodingKey::from_secret(SECRET),
            ).unwrap();

            return HttpResponse::Ok().json(serde_json::json!({ "token": token }));
        }
    }

    HttpResponse::Unauthorized().body("Invalid username or password")
}

// --- HANDLERS: TODOS ---

#[get("/todos")]
async fn get_todos(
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
        eprintln!("Get Todos Error: {:?}", e);
        actix_web::error::ErrorInternalServerError("Db Error")
    })?;

    Ok(HttpResponse::Ok().json(todos))
}

#[post("/todos")]
async fn create_todo(
    claims: Claims,
    req: web::Json<CreateTodoRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> Result<impl Responder, Error> {
    // FIXED: Using runtime query
    let result = sqlx::query("INSERT INTO todos (owner_id, title) VALUES (?, ?)")
        .bind(claims.id)
        .bind(&req.title)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) => {
            // Fetch the newly created todo
            let new_todo = sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = ?")
                .bind(res.last_insert_rowid())
                .fetch_one(pool.get_ref())
                .await
                .map_err(|_| actix_web::error::ErrorInternalServerError("Db Error"))?;
            
            Ok(HttpResponse::Created().json(new_todo))
        }
        Err(e) => {
            eprintln!("Create Todo Error: {:?}", e);
            Err(actix_web::error::ErrorInternalServerError("Failed to create todo"))
        },
    }
}

#[put("/todos/{id}")]
async fn update_todo(
    claims: Claims,
    path: web::Path<i64>,
    req: web::Json<UpdateTodoRequest>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let todo_id = path.into_inner();

    let mut query = "UPDATE todos SET ".to_string();
    let mut has_update = false;

    if req.title.is_some() {
        query.push_str("title = ?, ");
        has_update = true;
    }
    if req.completed.is_some() {
        query.push_str("completed = ?, ");
        has_update = true;
    }
    
    if !has_update {
        return HttpResponse::BadRequest().body("No fields to update");
    }

    query = query[..query.len() - 2].to_string();
    query.push_str(" WHERE id = ? AND owner_id = ?");

    let mut q = sqlx::query(&query);
    
    if let Some(t) = &req.title { q = q.bind(t); }
    if let Some(c) = req.completed { q = q.bind(c); }
    q = q.bind(todo_id).bind(claims.id);

    match q.execute(pool.get_ref()).await {
        Ok(result) => {
            if result.rows_affected() == 0 {
                HttpResponse::NotFound().body("Todo not found or not authorized")
            } else {
                HttpResponse::Ok().body("Updated")
            }
        }
        Err(e) => {
            eprintln!("Update Error: {:?}", e);
            HttpResponse::InternalServerError().body("Db Error")
        },
    }
}

#[delete("/todos/{id}")]
async fn delete_todo(
    claims: Claims,
    path: web::Path<i64>,
    pool: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let todo_id = path.into_inner();

    // FIXED: Using runtime query
    let result = sqlx::query("DELETE FROM todos WHERE id = ? AND owner_id = ?")
        .bind(todo_id)
        .bind(claims.id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) => {
            if res.rows_affected() == 0 {
                HttpResponse::NotFound().body("Todo not found or not authorized")
            } else {
                HttpResponse::NoContent().finish()
            }
        }
        Err(e) => {
            eprintln!("Delete Error: {:?}", e);
            HttpResponse::InternalServerError().body("Db Error")
        },
    }
}

// --- DATABASE SETUP ---

async fn initialize_db(pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL
        );"
    ).execute(pool).await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            owner_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            completed BOOLEAN NOT NULL DEFAULT 0,
            FOREIGN KEY (owner_id) REFERENCES users(id)
        );"
    ).execute(pool).await?;

    Ok(())
}

// --- MAIN ---

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok(); 

    // Use a file path for SQLite
    let database_url = "sqlite://sqlite.db".to_string();

    if !std::path::Path::new("sqlite.db").exists() {
        std::fs::File::create("sqlite.db")?;
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to DB");

    initialize_db(&pool).await.expect("Failed to initialize DB tables");

    // CHANGED: Port to 7878
    println!("Server running at http://127.0.0.1:7878");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(register)
            .service(login)
            .service(
                web::scope("/api")
                    .service(get_todos)
                    .service(create_todo)
                    .service(update_todo)
                    .service(delete_todo)
            )
    })
    .bind(("127.0.0.1", 7878))?
    .run()
    .await
}