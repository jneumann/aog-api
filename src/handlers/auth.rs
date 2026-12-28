use actix_web::{post, web, HttpResponse, Responder};
use actix_web::error::ErrorInternalServerError;
use argon2::{password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use crate::models::{AuthRequest};
use crate::auth::create_jwt;
use crate::db::{DbPool};
use diesel::prelude::*;
use diesel::r2d2::PoolError;
use diesel::result::{DatabaseErrorKind, Error as DieselError};

#[post("/register")]
pub async fn register(req: web::Json<AuthRequest>, pool: web::Data<DbPool>) -> impl Responder {
    // Hashing and Diesel queries both block, so run them off the async workers.
    let result = web::block(move || {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(req.password.as_bytes(), &salt)
            .unwrap()
            .to_string();

        let mut conn = pool.get()?;

        Ok::<_, PoolError>(
            diesel::insert_into(crate::schema::users::table)
                .values((
                    crate::schema::users::username.eq(&req.username),
                    crate::schema::users::password_hash.eq(&hash),
                ))
                .execute(&mut conn),
        )
    })
    .await;

    match result {
        Ok(Ok(Ok(_))) => HttpResponse::Created().finish(),
        Ok(Ok(Err(DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _)))) => {
            HttpResponse::Conflict().body("User exists")
        }
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[post("/login")]
pub async fn login(
    req: web::Json<AuthRequest>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<HttpResponse> {
    let user = web::block(move || {
        let mut conn = pool.get()?;

        let user = crate::schema::users::table
            .filter(crate::schema::users::username.eq(&req.username))
            .select(crate::models::db::User::as_select())
            .first(&mut conn)
            .optional()?;

        // Keep the user only if the password matches
        let user = user.filter(|u| {
            PasswordHash::new(&u.password_hash).is_ok_and(|hash| {
                Argon2::default()
                    .verify_password(req.password.as_bytes(), &hash)
                    .is_ok()
            })
        });

        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(user)
    })
    .await?
    .map_err(ErrorInternalServerError)?;

    match user {
        Some(user) => {
            let token = create_jwt(user.id, &user.username);
            Ok(HttpResponse::Ok().json(serde_json::json!({ "token": token })))
        }
        None => Ok(HttpResponse::Unauthorized().body("Invalid username or password")),
    }
}