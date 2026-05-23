mod config;
mod db;
mod error;

use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env().expect("Failed to load config");
    let pool = db::connect(&config.database_url).await.expect("Failed to connect to database");

    let app = axum::Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }));

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("Failed to bind address");
    axum::serve(listener, app).await.expect("Server error");
}
