use diesel::prelude::*;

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
