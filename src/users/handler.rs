use sqlx::MySqlPool;

use crate::users::service;

pub async fn user_handler(
    pool: &MySqlPool,
) {

    service::create_user_service(
        pool,
        String::from("admin@gmail.com"),
        String::from("Admin"),
        String::from("123456"),
    ).await;

    service::get_users_service(pool).await;

    service::update_user_service(
        pool,
        1,
        String::from("new@gmail.com"),
        String::from("New Admin"),
        String::from("999999"),
    ).await;

    service::delete_user_service(
        pool,
        1,
    ).await;

}