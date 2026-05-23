mod auth;
mod config;
mod db;
mod error;
mod import;
mod nav;

use axum::{middleware as axum_middleware, Extension};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env().expect("Failed to load config");
    let pool = db::connect(&config.database_url).await.expect("Failed to connect to database");

    sqlx::migrate!().run(&pool).await.expect("Failed to run migrations");

    let jwt_secret = auth::middleware::JwtSecret(config.jwt_secret.clone());

    let public_routes = axum::Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }))
        .route("/api/auth/register", axum::routing::post(auth::handler::register))
        .route("/api/auth/login", axum::routing::post(auth::handler::login));

    let protected_routes = axum::Router::new()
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
        .layer(Extension(jwt_secret));

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("Failed to bind address");
    axum::serve(listener, app).await.expect("Server error");
}
