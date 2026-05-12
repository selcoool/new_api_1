use sqlx::MySqlPool;

use crate::users::{
    repository,
    model::User,
};

pub async fn create_user_service(
    pool: &MySqlPool,
    email: String,
    name: String,
    password: String,
) {

    let user = User {
        id: 0,
        email,
        name,
        password,
    };

    repository::create_user(
        pool,
        user,
    ).await;

}

pub async fn get_users_service(
    pool: &MySqlPool,
) {

    repository::get_users(pool).await;

}

pub async fn update_user_service(
    pool: &MySqlPool,
    id: i32,
    email: String,
    name: String,
    password: String,
) {

    let user = User {
        id,
        email,
        name,
        password,
    };

    repository::update_user(
        pool,
        user,
    ).await;

}

pub async fn delete_user_service(
    pool: &MySqlPool,
    id: i32,
) {

    repository::delete_user(
        pool,
        id,
    ).await;

}