use axum::{Json, extract::State, Extension};
use bcrypt::verify;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use super::captcha::SharedCaptchaStore;
use super::middleware::{AuthUser, JwtSecret};
use super::{AuthRequest, AuthResponse};

#[derive(Serialize)]
pub struct MeResponse {
    pub username: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
}

pub async fn login(
    State(pool): State<PgPool>,
    Extension(jwt_secret): Extension<JwtSecret>,
    Extension(captcha_store): Extension<SharedCaptchaStore>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<std::net::SocketAddr>,
    Json(req): Json<AuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(AppError::Auth("用户名或密码错误".into()));
    }

    let ip = addr.ip().to_string();

    // Check if CAPTCHA is required
    let (_fails, need_captcha) = captcha_store.check_failure(&ip).await;
    if need_captcha {
        match (req.captcha_id.as_deref(), req.captcha_code.as_deref()) {
            (Some(id), Some(code)) => {
                if !captcha_store.verify(id, code).await {
                    return Err(AppError::Validation("验证码错误".into()));
                }
            }
            _ => {
                return Err(AppError::Validation("需要验证码".into()));
            }
        }
    }

    let (user_id, password_hash, role, disabled): (Uuid, String, String, bool) =
        sqlx::query_as(
            "SELECT id, password, role, disabled FROM users WHERE username = $1"
        )
        .bind(&req.username)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::Auth("用户名或密码错误".into()))?;

    if disabled {
        return Err(AppError::Auth("账号已被禁用".into()));
    }

    let valid = verify(&req.password, &password_hash)
        .map_err(|_| AppError::Auth("用户名或密码错误".into()))?;

    if !valid {
        return Err(AppError::Auth("用户名或密码错误".into()));
    }

    captcha_store.reset_failure(&ip).await;

    let token = super::middleware::create_token(
        user_id.to_string(),
        role.clone(),
        &jwt_secret.0,
    )?;

    Ok(Json(AuthResponse { token, role }))
}

pub async fn me(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<MeResponse>, AppError> {
    let (username, role): (String, String) = sqlx::query_as(
        "SELECT username, role FROM users WHERE id = $1"
    )
    .bind(auth_user.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(MeResponse { username, role }))
}

pub async fn change_password(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<axum::http::StatusCode, AppError> {
    if req.new_password.len() < 6 {
        return Err(AppError::Validation("密码至少6位".into()));
    }

    let current_hash: (String,) = sqlx::query_as(
        "SELECT password FROM users WHERE id = $1"
    )
    .bind(auth_user.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    let valid = verify(&req.old_password, &current_hash.0)
        .unwrap_or(false);

    if !valid {
        return Err(AppError::Auth("原密码错误".into()));
    }

    let new_hash = bcrypt::hash(&req.new_password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::Auth("Failed to hash password".into()))?;

    sqlx::query("UPDATE users SET password = $1 WHERE id = $2")
        .bind(&new_hash)
        .bind(auth_user.user_id)
        .execute(&pool)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct CaptchaResponse {
    pub captcha_id: String,
    pub image: String,
}

pub async fn get_captcha(
    State(_pool): State<PgPool>,
    Extension(store): Extension<SharedCaptchaStore>,
) -> Result<Json<CaptchaResponse>, AppError> {
    let (captcha_id, image) = store.generate().await;
    Ok(Json(CaptchaResponse { captcha_id, image }))
}
