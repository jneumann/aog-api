use diesel::prelude::*;
use chrono::NaiveDateTime;

#[derive(HasQuery)]
#[diesel(table_name = crate::schema::users)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

#[derive(HasQuery, serde::Serialize)]
#[diesel(table_name = crate::schema::todos)]
pub struct Todo {
    pub id: i64,
    pub owner_id: i64,
    pub title: String,
    pub completed: bool,
}

#[derive(HasQuery, serde::Serialize)]
#[diesel(table_name = crate::schema::people)]
pub struct Person {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
}

#[derive(HasQuery, serde::Serialize)]
#[diesel(table_name = crate::schema::grievances)]
pub struct Grievance {
    pub id: i64,
    pub owner_id: i64,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
