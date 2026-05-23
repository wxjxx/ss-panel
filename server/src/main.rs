mod auth;
mod config;
mod db;
mod error;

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
        .route("/api/items", axum::routing::get(|| async { "TODO: list items" }))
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
