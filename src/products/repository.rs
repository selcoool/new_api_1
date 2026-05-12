use sqlx::MySqlPool;

use crate::products::model::Product;

pub async fn create_product(
    pool: &MySqlPool,
    product: Product,
) {

    sqlx::query(
        "
        INSERT INTO products (
            name_product,
            price_product
        )
        VALUES (?, ?)
        "
    )
    .bind(product.name_product)
    .bind(product.price_product)
    .execute(pool)
    .await
    .unwrap();

    println!("CREATE PRODUCT SUCCESS");

}

pub async fn get_products(
    pool: &MySqlPool,
) {

    let rows = sqlx::query_as::<_, (i32, String, i32)>(
        "
        SELECT
            id,
            name_product,
            price_product
        FROM products
        "
    )
    .fetch_all(pool)
    .await
    .unwrap();

    for row in rows {

        println!("ID: {}", row.0);

        println!("NAME PRODUCT: {}", row.1);

        println!("PRICE PRODUCT: {}", row.2);

        println!("====================");

    }

}

pub async fn update_product(
    pool: &MySqlPool,
    product: Product,
) {

    sqlx::query(
        "
        UPDATE products
        SET
            name_product = ?,
            price_product = ?
        WHERE id = ?
        "
    )
    .bind(product.name_product)
    .bind(product.price_product)
    .bind(product.id)
    .execute(pool)
    .await
    .unwrap();

    println!("UPDATE PRODUCT SUCCESS");

}

pub async fn delete_product(
    pool: &MySqlPool,
    id: i32,
) {

    sqlx::query(
        "
        DELETE FROM products
        WHERE id = ?
        "
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();

    println!("DELETE PRODUCT SUCCESS");

}