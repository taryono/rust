mod config;
mod entities;
mod handlers;
mod middleware;
mod repositories;
mod routes;

use crate::config::cors_config;
use actix_web::{App, HttpServer, web};
use dotenv::dotenv;
use sea_orm::{Database, DatabaseConnection};
use std::env;

async fn establish_connection() -> DatabaseConnection {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    Database::connect(&database_url)
        .await
        .expect("Failed to connect to database")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    let db: DatabaseConnection = establish_connection().await;
    let db_data: web::Data<DatabaseConnection> = web::Data::new(db);
    println!("🚀 Server running at http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .wrap(cors_config())
            .app_data(db_data.clone())
            .configure(routes::config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
