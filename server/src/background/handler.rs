use std::path::PathBuf;

use axum::{extract::{Multipart, Query, State, Path, Extension}, Json};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::middleware::AuthUser;
use crate::error::AppError;

const UPLOAD_DIR: &str = "uploads";
const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10MB

fn ensure_upload_dir() -> PathBuf {
    let dir = PathBuf::from(UPLOAD_DIR);
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundInfo {
    pub id: Uuid,
    pub file_path: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list_backgrounds(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<Vec<BackgroundInfo>>, AppError> {
    let bgs = sqlx::query_as::<_, BackgroundInfo>(
        "SELECT id, file_path, created_at FROM backgrounds WHERE user_id = $1 ORDER BY created_at DESC"
    )
    .bind(auth.user_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(bgs))
}

pub async fn upload_background(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    mut multipart: Multipart,
) -> Result<(axum::http::StatusCode, Json<BackgroundInfo>), AppError> {
    ensure_upload_dir();

    while let Ok(Some(field)) = multipart.next_field().await {
        let content_type = field.content_type().map(|s| s.to_string());
        let is_image = content_type.as_deref().map_or(false, |ct| {
            ct == "image/png" || ct == "image/jpeg" || ct == "image/gif" || ct == "image/svg+xml" || ct == "image/webp"
        });

        if !is_image {
            return Err(AppError::Validation("仅支持 PNG、JPEG、GIF、SVG、WebP 格式".into()));
        }

        let data = field.bytes().await.map_err(|e| {
            AppError::Internal(format!("读取文件失败: {}", e))
        })?;

        if data.len() > MAX_FILE_SIZE {
            return Err(AppError::Validation("文件大小不能超过 10MB".into()));
        }

        let ext = content_type.as_deref().map_or("png", |ct| {
            match ct {
                "image/jpeg" => "jpg",
                "image/png" => "png",
                "image/gif" => "gif",
                "image/svg+xml" => "svg",
                "image/webp" => "webp",
                _ => "png",
            }
        });

        let filename = format!("bg_{}.{}", Uuid::new_v4(), ext);
        let file_path = ensure_upload_dir().join(&filename);

        tokio::fs::write(&file_path, &data).await.map_err(|e| {
            AppError::Internal(format!("保存文件失败: {}", e))
        })?;

        let url = format!("/uploads/{}", filename);
        let id = Uuid::new_v4();

        sqlx::query(
            "INSERT INTO backgrounds (id, user_id, file_path) VALUES ($1, $2, $3)"
        )
        .bind(id)
        .bind(auth.user_id)
        .bind(&url)
        .execute(&pool)
        .await
        .map_err(|e| AppError::Internal(format!("保存背景记录失败: {}", e)))?;

        let bg = sqlx::query_as::<_, BackgroundInfo>(
            "SELECT id, file_path, created_at FROM backgrounds WHERE id = $1"
        )
        .bind(id)
        .fetch_one(&pool)
        .await?;

        return Ok((axum::http::StatusCode::CREATED, Json(bg)));
    }

    Err(AppError::Validation("未上传文件".into()))
}

pub async fn delete_background(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(bg_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    let bg = sqlx::query_as::<_, (String,)>(
        "SELECT file_path FROM backgrounds WHERE id = $1 AND user_id = $2"
    )
    .bind(bg_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .map(|r| r.0)
    .ok_or_else(|| AppError::NotFound("背景不存在".into()))?;

    let path = PathBuf::from(&bg);
    if path.exists() {
        tokio::fs::remove_file(&path).await.ok();
    }

    sqlx::query("DELETE FROM backgrounds WHERE id = $1")
        .bind(bg_id)
        .execute(&pool)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

// ── Bing Wallpaper ──

const BING_API: &str = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8";

#[derive(Deserialize)]
pub struct BingQuery {
    n: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BingImageInfo {
    pub id: String,
    pub title: String,
    pub full_url: String,
    pub thumbnail_url: String,
    pub copyright: String,
}

#[derive(Serialize)]
pub struct BingWallpaperResponse {
    pub images: Vec<BingImageInfo>,
}

pub async fn list_bing_wallpapers(
    Query(q): Query<BingQuery>,
) -> Result<Json<BingWallpaperResponse>, AppError> {
    let n = q.n.unwrap_or(8).min(8);
    let url = format!("{}&n={}", BING_API, n);

    let client = reqwest::Client::new();
    let resp = client.get(&url).send().await.map_err(|e| {
        AppError::Internal(format!("获取 Bing 壁纸失败: {}", e))
    })?;

    let data: serde_json::Value = resp.json().await.map_err(|e| {
        AppError::Internal(format!("解析 Bing 数据失败: {}", e))
    })?;

    let images: Vec<BingImageInfo> = data["images"]
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .map(|img| {
            let urlbase = img["urlbase"].as_str().unwrap_or("");
            let hsh = img["hsh"].as_str().unwrap_or("0");
            BingImageInfo {
                id: format!("bing-{}", hsh),
                title: img["title"].as_str().unwrap_or("Bing 每日壁纸").to_string(),
                full_url: format!("https://www.bing.com{}_UHD.jpg", urlbase),
                thumbnail_url: format!("https://www.bing.com{}_640x480.jpg&pid=hp", urlbase),
                copyright: img["copyright"].as_str().unwrap_or("").to_string(),
            }
        })
        .collect();

    Ok(Json(BingWallpaperResponse { images }))
}

#[derive(Deserialize)]
pub struct BingDownloadRequest {
    #[serde(rename = "fullUrl")]
    pub full_url: String,
}

pub async fn download_bing_wallpaper(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<BingDownloadRequest>,
) -> Result<(axum::http::StatusCode, Json<BackgroundInfo>), AppError> {
    ensure_upload_dir();

    let client = reqwest::Client::new();
    let resp = client.get(&req.full_url).send().await.map_err(|e| {
        AppError::Internal(format!("下载 Bing 壁纸失败: {}", e))
    })?;

    if !resp.status().is_success() {
        return Err(AppError::Internal("Bing 壁纸下载失败".into()));
    }

    let data = resp.bytes().await.map_err(|e| {
        AppError::Internal(format!("读取壁纸数据失败: {}", e))
    })?;

    if data.len() > MAX_FILE_SIZE {
        return Err(AppError::Validation("壁纸文件过大".into()));
    }

    // Detect content type from magic bytes
    let ext = if data.len() >= 4 && &data[..4] == b"\x89PNG" {
        "png"
    } else {
        "jpg"
    };

    let filename = format!("bing_{}.{}", Uuid::new_v4(), ext);
    let file_path = ensure_upload_dir().join(&filename);

    tokio::fs::write(&file_path, &data).await.map_err(|e| {
        AppError::Internal(format!("保存壁纸失败: {}", e))
    })?;

    let url = format!("/uploads/{}", filename);
    let id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO backgrounds (id, user_id, file_path) VALUES ($1, $2, $3)"
    )
    .bind(id)
    .bind(auth.user_id)
    .bind(&url)
    .execute(&pool)
    .await
    .map_err(|e| AppError::Internal(format!("保存背景记录失败: {}", e)))?;

    let bg = sqlx::query_as::<_, BackgroundInfo>(
        "SELECT id, file_path, created_at FROM backgrounds WHERE id = $1"
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;

    Ok((axum::http::StatusCode::CREATED, Json(bg)))
}
