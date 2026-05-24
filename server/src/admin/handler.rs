use axum::{Json, extract::{State, Path}, Extension};
use sqlx::PgPool;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::auth::middleware::AuthUser;

// Admin guard — check role inline since we don't have separate admin middleware
fn check_admin(user: &AuthUser) -> Result<(), AppError> {
    if user.role != "admin" {
        return Err(AppError::Auth("Admin access required".into()));
    }
    Ok(())
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub role: String,
    pub disabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    #[serde(default = "default_role")]
    pub role: String,
    pub password: String,
}

fn default_role() -> String { "user".into() }

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    pub password: Option<String>,
    pub role: Option<String>,
    pub disabled: Option<bool>,
}

// List users
pub async fn list_users(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<Vec<UserInfo>>, AppError> {
    check_admin(&auth_user)?;

    let users = sqlx::query_as!(
        UserInfo,
        "SELECT id, username, role, disabled, created_at FROM users ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(users))
}

// Create user
pub async fn create_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<UserInfo>, AppError> {
    check_admin(&auth_user)?;

    if req.username.trim().is_empty() || req.password.len() < 6 {
        return Err(AppError::Validation("用户名不能为空，密码至少6位".into()));
    }

    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::Auth("Failed to hash password".into()))?;

    let user = sqlx::query_as!(
        UserInfo,
        "INSERT INTO users (id, username, password, role) VALUES ($1, $2, $3, $4) RETURNING id, username, role, disabled, created_at",
        Uuid::new_v4(),
        req.username.trim(),
        password_hash,
        req.role,
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(ref dbe) = e {
            if dbe.constraint() == Some("users_username_key") {
                return AppError::Validation("用户名已存在".into());
            }
        }
        AppError::Database(e)
    })?;

    Ok(Json(user))
}

// Update user
pub async fn update_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserInfo>, AppError> {
    check_admin(&auth_user)?;

    // Cannot modify self
    if user_id == auth_user.user_id {
        return Err(AppError::Validation("不能修改自己的账号".into()));
    }

    if let Some(username) = req.username.as_deref() {
        sqlx::query("UPDATE users SET username = $1 WHERE id = $2")
            .bind(username.trim())
            .bind(user_id)
            .execute(&pool)
            .await
            .map_err(|e| {
                if let sqlx::Error::Database(ref dbe) = e {
                    if dbe.constraint() == Some("users_username_key") {
                        return AppError::Validation("用户名已存在".into());
                    }
                }
                AppError::Database(e)
            })?;
    }
    if let Some(password) = req.password.as_deref() {
        if password.len() >= 6 {
            let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)
                .map_err(|_| AppError::Auth("Failed to hash".into()))?;
            sqlx::query("UPDATE users SET password = $1 WHERE id = $2")
                .bind(&hash).bind(user_id).execute(&pool).await?;
        }
    }
    if let Some(ref role) = req.role {
        sqlx::query("UPDATE users SET role = $1 WHERE id = $2")
            .bind(role).bind(user_id).execute(&pool).await?;
    }
    if let Some(disabled) = req.disabled {
        sqlx::query("UPDATE users SET disabled = $1 WHERE id = $2")
            .bind(disabled).bind(user_id).execute(&pool).await?;
    }

    let user = sqlx::query_as!(
        UserInfo,
        "SELECT id, username, role, disabled, created_at FROM users WHERE id = $1",
        user_id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(user))
}

// Delete user
pub async fn delete_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path(user_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    check_admin(&auth_user)?;

    if user_id == auth_user.user_id {
        return Err(AppError::Validation("不能删除自己的账号".into()));
    }

    let rows = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await?
        .rows_affected();

    if rows == 0 {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(axum::http::StatusCode::NO_CONTENT)
}
