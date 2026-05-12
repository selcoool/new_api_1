use sqlx::MySqlPool;

use crate::products::{
    repository,
    model::Product,
};

pub async fn create_product_service(
    pool: &MySqlPool,
    name_product: String,
    price_product: i32,
) {

    let product = Product {
        id: 0,
        name_product,
        price_product,
    };

    repository::create_product(
        pool,
        product,
    ).await;

}

pub async fn get_products_service(
    pool: &MySqlPool,
) {

    repository::get_products(pool).await;

}

pub async fn update_product_service(
    pool: &MySqlPool,
    id: i32,
    name_product: String,
    price_product: i32,
) {

    let product = Product {
        id,
        name_product,
        price_product,
    };

    repository::update_product(
        pool,
        product,
    ).await;

}

pub async fn delete_product_service(
    pool: &MySqlPool,
    id: i32,
) {

    repository::delete_product(
        pool,
        id,
    ).await;

}