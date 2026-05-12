use sqlx::{
    mysql::MySqlPoolOptions,
    MySqlPool,
};

pub async fn connect_db() -> MySqlPool {

    MySqlPoolOptions::new()
        .max_connections(5)
        .connect("mysql://root:159753@localhost/crud_mysql")
        .await
        .unwrap()

}


// CREATE DATABASE crud_mysql;

// CREATE TABLE users (

//     id INT PRIMARY KEY AUTO_INCREMENT,

//     email VARCHAR(255),

//     name VARCHAR(255),

//     password VARCHAR(255)

// );
// CREATE TABLE products (

//     id INT PRIMARY KEY AUTO_INCREMENT,

//     name_product VARCHAR(255),

//     price_product INT

// );


