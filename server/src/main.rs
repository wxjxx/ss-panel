mod auth;
mod config;
mod db;
mod error;
mod import;
mod nav;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{middleware as axum_middleware, Extension};
use auth::captcha::{CaptchaStore, SharedCaptchaStore};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env().unwrap_or_else(|e| {
        tracing::error!("Failed to load config: {}", e);
        std::process::exit(1);
    });

    let pool = db::connect(&config.database_url).await.unwrap_or_else(|e| {
        tracing::error!("Failed to connect to database: {}", e);
        std::process::exit(1);
    });

    sqlx::migrate!().run(&pool).await.unwrap_or_else(|e| {
        tracing::error!("Failed to run migrations: {}", e);
        std::process::exit(1);
    });

    let jwt_secret = auth::middleware::JwtSecret(config.jwt_secret.clone());
    let captcha_store: SharedCaptchaStore = Arc::new(CaptchaStore::new());

    let public_routes = axum::Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }))
        .route("/api/auth/login", axum::routing::post(auth::handler::login));

    let protected_routes = axum::Router::new()
        .route("/api/auth/me", axum::routing::get(auth::handler::me))
        .route("/api/auth/password", axum::routing::put(auth::handler::change_password))
        .route("/api/items", axum::routing::get(nav::handler::list_items).post(nav::handler::create_item))
        .route("/api/items/reorder", axum::routing::patch(nav::handler::reorder_items))
        .route("/api/items/{id}", axum::routing::put(nav::handler::update_item).delete(nav::handler::delete_item))
        .route("/api/categories", axum::routing::get(nav::handler::list_categories).post(nav::handler::create_category))
        .route("/api/categories/{id}", axum::routing::put(nav::handler::update_category).delete(nav::handler::delete_category))
        .route("/api/export", axum::routing::get(import::handler::export_all))
        .route("/api/import", axum::routing::post(import::handler::import_all))
        .layer(axum_middleware::from_fn(auth::middleware::auth_middleware));

    let app = axum::Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(pool.clone())
        .layer(Extension(jwt_secret))
        .layer(Extension(captcha_store));

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap_or_else(|e| {
        tracing::error!("Failed to bind address {}: {}", addr, e);
        std::process::exit(1);
    });

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap_or_else(|e| {
        tracing::error!("Server error: {}", e);
        std::process::exit(1);
    });
}
