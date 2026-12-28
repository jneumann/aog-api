use actix_web::{dev::Payload, error::ErrorUnauthorized, http::header, FromRequest, HttpRequest};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::future::{ready, Ready};
use chrono::{Duration, Utc};

pub const SECRET: &[u8] = b"my_super_secret_key";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub id: i64,
    pub exp: usize,
}

pub fn create_jwt(id: i64, username: &str) -> String {
    let exp = Utc::now() + Duration::hours(24);
    let claims = Claims {
        sub: username.to_string(),
        id: id.into(),
        exp: exp.timestamp() as usize,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(SECRET)).unwrap()
}

impl FromRequest for Claims {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let auth_header = req.headers().get(header::AUTHORIZATION);
        if let Some(auth_val) = auth_header.and_then(|v| v.to_str().ok()) {
            if auth_val.starts_with("Bearer ") {
                let token = auth_val.trim_start_matches("Bearer ");
                let validation = Validation::new(Algorithm::HS256);
                if let Ok(data) = decode::<Claims>(token, &DecodingKey::from_secret(SECRET), &validation) {
                    return ready(Ok(data.claims));
                }
            }
        }
        ready(Err(ErrorUnauthorized("Invalid or missing token")))
    }
}