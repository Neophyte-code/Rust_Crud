use crate::models::{CreateUser, User};
use axum::{
    Json,
    extract::{Path, State},
};
use sqlx::PgPool;

//Get Users
pub async fn get_users(State(pool): State<PgPool>) -> Json<Vec<User>> {
    let users = sqlx::query_as::<_, User>("Select * from users")
        .fetch_all(&pool)
        .await
        .unwrap();

    Json(users)
}

//create users
pub async fn create_user(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Json<&'static str> {
    sqlx::query("insert into users (name, email) values ($1, $2)")
        .bind(payload.name)
        .bind(payload.email)
        .execute(&pool)
        .await
        .unwrap();

    Json("User Created")
}

//delete user
pub async fn delete_user(State(pool): State<PgPool>, Path(id): Path<i32>) -> Json<&'static str> {
    sqlx::query("delete from users where id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    Json("User deleted")
}
