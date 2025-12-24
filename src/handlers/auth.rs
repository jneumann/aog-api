use actix_web::{post, web, HttpResponse, Responder};
use argon2::{password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use sqlx::{Pool, Sqlite};
use crate::models::{AuthRequest, User};
use crate::auth::create_jwt;

#[post("/register")]
pub async fn register(req: web::Json<AuthRequest>, pool: web::Data<Pool<Sqlite>>) -> impl Responder {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(req.password.as_bytes(), &salt).unwrap().to_string();

    match sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
        .bind(&req.username).bind(hash).execute(pool.get_ref()).await 
    {
        Ok(_) => HttpResponse::Created().finish(),
        Err(_) => HttpResponse::Conflict().body("User exists"),
    }
}

#[post("/login")]
pub async fn login(req: web::Json<AuthRequest>, pool: web::Data<Pool<Sqlite>>) -> impl Responder {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ?")
        .bind(&req.username).fetch_optional(pool.get_ref()).await.ok().flatten();

    if let Some(user) = user {
        let parsed_hash = PasswordHash::new(&user.password_hash).unwrap();
        if Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash).is_ok() {
            let token = create_jwt(user.id, &user.username);
            return HttpResponse::Ok().json(serde_json::json!({ "token": token }));
        }
    }
    HttpResponse::Unauthorized().finish()
}