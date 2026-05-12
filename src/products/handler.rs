use sqlx::MySqlPool;

use crate::products::service;

pub async fn product_handler(
    pool: &MySqlPool,
) {

    service::create_product_service(
        pool,
        String::from("Iphone 16"),
        3000,
    ).await;

    service::get_products_service(pool).await;

    service::update_product_service(
        pool,
        1,
        String::from("Macbook"),
        5000,
    ).await;

    service::delete_product_service(
        pool,
        1,
    ).await;

}