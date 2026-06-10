mod admin;
mod auth;
mod background;
mod config;
mod db;
mod error;
mod import;
mod nav;
mod upload;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{middleware as axum_middleware, extract::DefaultBodyLimit, Extension};
use auth::captcha::{CaptchaStore, SharedCaptchaStore};
use tower_http::cors::{CorsLayer, Any};
use tower_http::services::ServeDir;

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

    // Run database migrations
    sqlx::migrate!().run(&pool).await.unwrap_or_else(|e| {
        tracing::error!("Failed to run migrations: {}", e);
        std::process::exit(1);
    });

    // Seed first admin if no users exist
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap_or((0,));
    if count.0 == 0 {
        let hash = bcrypt::hash("admin123", bcrypt::DEFAULT_COST)
            .expect("Failed to hash default password");
        sqlx::query("INSERT INTO users (id, username, password, role) VALUES (gen_random_uuid(), 'admin', $1, 'admin')")
            .bind(&hash)
            .execute(&pool)
            .await
            .unwrap_or_else(|e| {
                tracing::error!("Failed to create default admin: {}", e);
                std::process::exit(1);
            });
        tracing::warn!("No users found, created default admin (admin/admin123)");
    }

    let jwt_secret = auth::middleware::JwtSecret(config.jwt_secret.clone());
    let captcha_store: SharedCaptchaStore = Arc::new(CaptchaStore::new());

    let public_routes = axum::Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }))
        .route("/api/auth/captcha", axum::routing::get(auth::handler::get_captcha))
        .route("/api/auth/login", axum::routing::post(auth::handler::login))
        .route("/api/auth/refresh", axum::routing::post(auth::handler::refresh))
        .route("/api/bing/wallpapers", axum::routing::get(background::handler::list_bing_wallpapers));

    let protected_routes = axum::Router::new()
        .route("/api/auth/me", axum::routing::get(auth::handler::me))
        .route("/api/auth/password", axum::routing::put(auth::handler::change_password))
        .route("/api/items", axum::routing::get(nav::handler::list_items).post(nav::handler::create_item))
        .route("/api/items/reorder", axum::routing::patch(nav::handler::reorder_items))
        .route("/api/items/{id}", axum::routing::put(nav::handler::update_item).delete(nav::handler::delete_item))
        .route("/api/categories", axum::routing::get(nav::handler::list_categories).post(nav::handler::create_category))
        .route("/api/categories/reorder", axum::routing::patch(nav::handler::reorder_categories))
        .route("/api/categories/{id}", axum::routing::put(nav::handler::update_category).delete(nav::handler::delete_category))
        .route("/api/favicon", axum::routing::get(nav::handler::fetch_favicon))
        .route("/api/page-meta", axum::routing::get(nav::handler::fetch_page_meta))
        .route("/api/upload", axum::routing::post(upload::handler::upload_file).layer(DefaultBodyLimit::max(10 * 1024 * 1024)))
        .route("/api/backgrounds", axum::routing::get(background::handler::list_backgrounds).post(background::handler::upload_background).layer(DefaultBodyLimit::max(15 * 1024 * 1024)))
        .route("/api/backgrounds/{id}", axum::routing::delete(background::handler::delete_background))
        .route("/api/bing/download", axum::routing::post(background::handler::download_bing_wallpaper))
        .route("/api/icons", axum::routing::get(upload::handler::list_icons).delete(upload::handler::delete_icon))
        .route("/api/icons/{id}", axum::routing::delete(upload::handler::delete_icon))
        .route("/api/export", axum::routing::get(import::handler::export_all))
        .route("/api/import", axum::routing::post(import::handler::import_all))
        .layer(axum_middleware::from_fn(auth::middleware::auth_middleware));

    let admin_routes = axum::Router::new()
        .route("/api/admin/users", axum::routing::get(admin::handler::list_users).post(admin::handler::create_user))
        .route("/api/admin/users/{id}", axum::routing::put(admin::handler::update_user).delete(admin::handler::delete_user))
        .layer(axum_middleware::from_fn(auth::middleware::auth_middleware));

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = axum::Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(admin_routes)
        .nest_service("/uploads", ServeDir::new("uploads"))
        .with_state(pool.clone())
        .layer(Extension(jwt_secret))
        .layer(Extension(captcha_store))
        .layer(cors);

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
