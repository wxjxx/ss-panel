use axum::{Json, extract::State, Extension};
use bcrypt::{hash, DEFAULT_COST};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use super::middleware::JwtSecret;
use super::{AuthRequest, AuthResponse};

pub async fn register(
    State(pool): State<PgPool>,
    Extension(jwt_secret): Extension<JwtSecret>,
    Json(req): Json<AuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let username = req.username.trim().to_string();
    if username.is_empty() {
        return Err(AppError::Validation("Username is required".into()));
    }
    if req.password.len() < 6 {
        return Err(AppError::Validation("Password must be at least 6 characters".into()));
    }

    let password_hash = hash(&req.password, DEFAULT_COST)
        .map_err(|_| AppError::Auth("Failed to hash password".into()))?;

    let user_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO users (id, username, password) VALUES ($1, $2, $3)"
    )
    .bind(user_id)
    .bind(&username)
    .bind(&password_hash)
    .execute(&pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(ref dbe) = e {
            if dbe.constraint() == Some("users_username_key") {
                return AppError::Validation("Username already taken".into());
            }
        }
        AppError::Database(e)
    })?;

    let role = "user".to_string();
    let token = super::middleware::create_token(user_id.to_string(), role.clone(), &jwt_secret.0)?;

    Ok(Json(AuthResponse { token, role }))
}

pub async fn login(
    State(pool): State<PgPool>,
    Extension(jwt_secret): Extension<JwtSecret>,
    Json(req): Json<AuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(AppError::Auth("Invalid username or password".into()));
    }

    let row = sqlx::query_as::<_, (Uuid, String, String)>(
        "SELECT id, password, role FROM users WHERE username = $1"
    )
    .bind(&req.username)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::Auth("Invalid username or password".into()))?;

    let (user_id, password_hash, role) = row;

    let valid = bcrypt::verify(&req.password, &password_hash)
        .map_err(|_| AppError::Auth("Invalid username or password".into()))?;

    if !valid {
        return Err(AppError::Auth("Invalid username or password".into()));
    }

    let token = super::middleware::create_token(user_id.to_string(), role.clone(), &jwt_secret.0)?;

    Ok(Json(AuthResponse { token, role }))
}
