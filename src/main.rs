mod config;
mod errors;
mod middleware;
mod models;
mod routes;
mod spotify;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

use config::Config;
use middleware::{create_rate_limiter, SecurityHeaders};
use spotify::SpotifyClient;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = Config::from_env();
    let port = config.port;
    let allowed_origins = config.allowed_origins.clone();
    let rate_limit_rpm = config.rate_limit_rpm;

    let spotify_client = Arc::new(SpotifyClient::new(&config));
    let rate_limiter = Arc::new(create_rate_limiter(rate_limit_rpm));

    tracing::info!("Starting server on port {port}");

    HttpServer::new(move || {
        let mut cors = Cors::default()
            .allowed_methods(vec!["GET"])
            .allowed_headers(vec!["content-type", "authorization"])
            .max_age(3600);

        if allowed_origins.is_empty() {
            cors = cors.allow_any_origin();
        } else {
            for origin in &allowed_origins {
                cors = cors.allowed_origin(origin);
            }
        }

        App::new()
            .wrap(SecurityHeaders)
            .wrap(cors)
            .app_data(web::Data::new(spotify_client.clone()))
            .app_data(web::Data::new(rate_limiter.clone()))
            .configure(routes::configure)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
