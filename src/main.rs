mod database {

    pub mod mysql;

}

mod users {

    pub mod handler;

    pub mod service;

    pub mod repository;

    pub mod model;

}

mod products {

    pub mod handler;

    pub mod service;

    pub mod repository;

    pub mod model;

}

use database::mysql::connect_db;

#[tokio::main]
async fn main() {

    let pool = connect_db().await;

    println!("USER CRUD");

    users::handler::user_handler(&pool).await;

    println!();

    println!("PRODUCT CRUD");

    products::handler::product_handler(&pool).await;

}