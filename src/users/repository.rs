use sqlx::MySqlPool;

use crate::users::model::User;

pub async fn create_user(
    pool: &MySqlPool,
    user: User,
) {

    sqlx::query(
        "
        INSERT INTO users (
            email,
            name,
            password
        )
        VALUES (?, ?, ?)
        "
    )
    .bind(user.email)
    .bind(user.name)
    .bind(user.password)
    .execute(pool)
    .await
    .unwrap();

    println!("CREATE USER SUCCESS");

}

pub async fn get_users(
    pool: &MySqlPool,
) {

    let rows = sqlx::query_as::<_, (i32, String, String, String)>(
        "
        SELECT
            id,
            email,
            name,
            password
        FROM users
        "
    )
    .fetch_all(pool)
    .await
    .unwrap();

    for row in rows {

        println!("ID: {}", row.0);

        println!("EMAIL: {}", row.1);

        println!("NAME: {}", row.2);

        println!("PASSWORD: {}", row.3);

        println!("====================");

    }

}

pub async fn update_user(
    pool: &MySqlPool,
    user: User,
) {

    sqlx::query(
        "
        UPDATE users
        SET
            email = ?,
            name = ?,
            password = ?
        WHERE id = ?
        "
    )
    .bind(user.email)
    .bind(user.name)
    .bind(user.password)
    .bind(user.id)
    .execute(pool)
    .await
    .unwrap();

    println!("UPDATE USER SUCCESS");

}

pub async fn delete_user(
    pool: &MySqlPool,
    id: i32,
) {

    sqlx::query(
        "
        DELETE FROM users
        WHERE id = ?
        "
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();

    println!("DELETE USER SUCCESS");

}