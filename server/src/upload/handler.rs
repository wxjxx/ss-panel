use std::path::PathBuf;

use axum::{extract::{Multipart, State, Path, Extension}, Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::middleware::AuthUser;
use crate::error::AppError;

const UPLOAD_DIR: &str = "uploads";
const MAX_FILE_SIZE: usize = 5 * 1024 * 1024; // 5MB

fn ensure_upload_dir() -> PathBuf {
    let dir = PathBuf::from(UPLOAD_DIR);
    std::fs::create_dir_all(&dir).ok();
    dir
}

// Upload a file, returns the URL path
pub async fn upload_file(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    ensure_upload_dir();

    while let Ok(Some(field)) = multipart.next_field().await {
        let content_type = field.content_type().map(|s| s.to_string());
        let is_image = content_type.as_deref().map_or(false, |ct| {
            ct == "image/png" || ct == "image/jpeg" || ct == "image/gif" || ct == "image/svg+xml" || ct == "image/x-icon" || ct == "image/webp"
        });

        if !is_image {
            return Err(AppError::Validation("仅支持 PNG、JPEG、GIF、SVG、ICO、WebP 格式".into()));
        }

        let data = field.bytes().await.map_err(|e| {
            AppError::Internal(format!("读取文件失败: {}", e))
        })?;

        if data.len() > MAX_FILE_SIZE {
            return Err(AppError::Validation("文件大小不能超过 5MB".into()));
        }

        let ext = content_type.as_deref().map_or("png", |ct| {
            match ct {
                "image/jpeg" => "jpg",
                "image/png" => "png",
                "image/gif" => "gif",
                "image/svg+xml" => "svg",
                "image/x-icon" => "ico",
                "image/webp" => "webp",
                _ => "png",
            }
        });

        let filename = format!("{}.{}", Uuid::new_v4(), ext);
        let file_path = ensure_upload_dir().join(&filename);

        tokio::fs::write(&file_path, &data).await.map_err(|e| {
            AppError::Internal(format!("保存文件失败: {}", e))
        })?;

        let url = format!("/uploads/{}", filename);

        // Also add to icons library for reuse
        sqlx::query(
            "INSERT INTO icons (id, user_id, domain, file_path, is_custom) VALUES ($1, $2, NULL, $3, TRUE)"
        )
        .bind(Uuid::new_v4())
        .bind(auth.user_id)
        .bind(&url)
        .execute(&pool)
        .await
        .map_err(|e| AppError::Internal(format!("保存图标到库失败: {}", e)))?;

        return Ok(Json(serde_json::json!({ "url": url })));
    }

    Err(AppError::Validation("未上传文件".into()))
}

// ── Icons CRUD ──

#[derive(serde::Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct IconInfo {
    pub id: Uuid,
    pub domain: Option<String>,
    pub file_path: String,
    pub is_custom: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list_icons(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<Vec<IconInfo>>, AppError> {
    let icons = sqlx::query_as::<_, IconInfo>(
        "SELECT id, domain, file_path, is_custom, created_at FROM icons WHERE user_id = $1 ORDER BY created_at DESC"
    )
    .bind(auth.user_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(icons))
}

pub async fn delete_icon(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(icon_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    let icon = sqlx::query_as::<_, (String,)>(
        "SELECT file_path FROM icons WHERE id = $1 AND user_id = $2"
    )
    .bind(icon_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .map(|r| r.0)
    .ok_or_else(|| AppError::NotFound("图标不存在".into()))?;

    // Delete file from disk
    let path = PathBuf::from(&icon);
    if path.exists() {
        tokio::fs::remove_file(&path).await.ok();
    }

    sqlx::query("DELETE FROM icons WHERE id = $1")
        .bind(icon_id)
        .execute(&pool)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

// Save a fetched favicon to the icons table and disk
pub async fn save_favicon_to_disk(
    pool: &PgPool,
    user_id: Uuid,
    domain: &str,
    bytes: &[u8],
) -> Result<String, AppError> {
    ensure_upload_dir();

    let ext = if bytes.len() >= 4 && &bytes[..4] == b"\x89PNG" {
        "png"
    } else if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        "jpg"
    } else if bytes.len() >= 4 && &bytes[..4] == b"GIF8" {
        "gif"
    } else if bytes.len() >= 4 && &bytes[..4] == b"\x00\x00\x01\x00" {
        "ico"
    } else {
        "png"
    };

    let filename = format!("{}.{}", Uuid::new_v4(), ext);
    let file_path = ensure_upload_dir().join(&filename);
    tokio::fs::write(&file_path, bytes).await.map_err(|e| {
        AppError::Internal(format!("保存图标失败: {}", e))
    })?;

    let url_path = format!("/uploads/{}", filename);

    // Check if icon for this domain already exists
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM icons WHERE user_id = $1 AND domain = $2",
    )
    .bind(user_id)
    .bind(domain)
    .fetch_one(pool)
    .await?;

    if existing == 0 {
        sqlx::query(
            "INSERT INTO icons (id, user_id, domain, file_path, is_custom) VALUES ($1, $2, $3, $4, FALSE)"
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(domain)
        .bind(&url_path)
        .execute(pool)
        .await?;
    }

    Ok(url_path)
}
