mod config;
mod models;
mod repositories;
mod services;
mod handlers;
mod routes;
mod dto;
mod errors;
mod middleware;

use actix_web::{middleware::Logger, web, App, HttpServer};
use dotenv::dotenv;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = config::database::create_pool(&database_url).await;

    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string());
    let server_url = format!("{}:{}", host, port);

    log::info!("Starting server at http://{}", server_url);

    HttpServer::new(move || {
        let cors = middleware::cors::configure_cors();
        
        App::new()
            .wrap(cors)
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::user_routes::configure)
    })
    .bind(&server_url)?
    .run()
    .await


}
