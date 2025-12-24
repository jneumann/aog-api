use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

#[derive(Serialize, FromRow, Clone)]
pub struct Todo {
    pub id: i64,
    pub owner_id: i64,
    pub title: String,
    pub completed: bool,
}

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
}

#[derive(Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

#[derive(Serialize, FromRow)]
pub struct Person {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
}

#[derive(Serialize, FromRow)]
pub struct Grievance {
    pub id: i64,
    pub owner_id: i64,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Deserialize)]
pub struct CreatePersonRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct CreateGrievanceRequest {
    pub title: String,
    pub description: String,
    pub person_ids: Vec<i64>, // List of people associated with this grievance
}