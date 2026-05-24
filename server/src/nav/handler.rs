use axum::{extract::{Query, Path, State}, Json, Extension};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::middleware::AuthUser;
use crate::error::AppError;
use crate::upload::handler::save_favicon_to_disk;
use super::dto::*;
use super::model::{NavItem, Category};

// ── Items ──

pub async fn list_items(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Query(q): Query<ItemQuery>,
) -> Result<Json<Vec<NavItem>>, AppError> {
    let items = if let Some(ref search) = q.search {
        let pattern = format!("%{}%", search);
        match q.category {
            Some(cat_id) => sqlx::query_as::<_, NavItem>(
                "SELECT * FROM nav_items WHERE user_id = $1 AND category_id = $2 AND (title ILIKE $3 OR url ILIKE $3) ORDER BY sort_order"
            )
            .bind(auth.user_id)
            .bind(cat_id)
            .bind(&pattern)
            .fetch_all(&pool)
            .await?,
            None => sqlx::query_as::<_, NavItem>(
                "SELECT * FROM nav_items WHERE user_id = $1 AND (title ILIKE $2 OR url ILIKE $2) ORDER BY sort_order"
            )
            .bind(auth.user_id)
            .bind(&pattern)
            .fetch_all(&pool)
            .await?,
        }
    } else {
        match q.category {
            Some(cat_id) => sqlx::query_as::<_, NavItem>(
                "SELECT * FROM nav_items WHERE user_id = $1 AND category_id = $2 ORDER BY sort_order"
            )
            .bind(auth.user_id)
            .bind(cat_id)
            .fetch_all(&pool)
            .await?,
            None => sqlx::query_as::<_, NavItem>(
                "SELECT * FROM nav_items WHERE user_id = $1 ORDER BY sort_order"
            )
            .bind(auth.user_id)
            .fetch_all(&pool)
            .await?,
        }
    };

    Ok(Json(items))
}

pub async fn create_item(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateItemRequest>,
) -> Result<(axum::http::StatusCode, Json<NavItem>), AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("Title is required".into()));
    }
    if req.url.trim().is_empty() {
        return Err(AppError::Validation("URL is required".into()));
    }

    let sort_order = req.sort_order.unwrap_or(0);

    let item = sqlx::query_as::<_, NavItem>(
        "INSERT INTO nav_items (id, user_id, category_id, title, url, icon, sort_order) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(req.category_id)
    .bind(req.title.trim())
    .bind(req.url.trim())
    .bind(req.icon)
    .bind(sort_order)
    .fetch_one(&pool)
    .await?;

    Ok((axum::http::StatusCode::CREATED, Json(item)))
}

pub async fn update_item(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(item_id): Path<Uuid>,
    Json(req): Json<UpdateItemRequest>,
) -> Result<Json<NavItem>, AppError> {
    let existing = sqlx::query_as::<_, NavItem>(
        "SELECT * FROM nav_items WHERE id = $1 AND user_id = $2"
    )
    .bind(item_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Item not found".into()))?;

    let title = req.title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.title);
    let url = req.url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.url);
    let icon = req.icon.or(existing.icon);
    let category_id = req.category_id.or(existing.category_id);
    let sort_order = req.sort_order.unwrap_or(existing.sort_order);

    let item = sqlx::query_as::<_, NavItem>(
        "UPDATE nav_items SET title = $1, url = $2, icon = $3, category_id = $4, sort_order = $5, updated_at = NOW() WHERE id = $6 AND user_id = $7 RETURNING *"
    )
    .bind(&title)
    .bind(&url)
    .bind(icon)
    .bind(category_id)
    .bind(sort_order)
    .bind(item_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Item not found".into()))?;

    Ok(Json(item))
}

pub async fn delete_item(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(item_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM nav_items WHERE id = $1 AND user_id = $2"
    )
    .bind(item_id)
    .bind(auth.user_id)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Item not found".into()));
    }

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn reorder_items(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<ReorderRequest>,
) -> Result<axum::http::StatusCode, AppError> {
    if req.items.is_empty() {
        return Ok(axum::http::StatusCode::OK);
    }

    let ids: Vec<Uuid> = req.items.iter().map(|e| e.id).collect();
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM nav_items WHERE id = ANY($1) AND user_id = $2"
    )
    .bind(&ids)
    .bind(auth.user_id)
    .fetch_one(&pool)
    .await?;

    if count.0 as usize != ids.len() {
        return Err(AppError::Validation("One or more items not found".into()));
    }

    let mut tx = pool.begin().await?;
    for entry in &req.items {
        sqlx::query(
            "UPDATE nav_items SET sort_order = $1, updated_at = NOW() WHERE id = $2 AND user_id = $3"
        )
        .bind(entry.sort_order)
        .bind(entry.id)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(axum::http::StatusCode::OK)
}

// ── Categories ──

pub async fn list_categories(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<Vec<Category>>, AppError> {
    let cats = sqlx::query_as::<_, Category>(
        "SELECT * FROM categories WHERE user_id = $1 ORDER BY sort_order"
    )
    .bind(auth.user_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(cats))
}

pub async fn create_category(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<(axum::http::StatusCode, Json<Category>), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::Validation("Category name is required".into()));
    }

    let sort_order = req.sort_order.unwrap_or(0);

    let cat = sqlx::query_as::<_, Category>(
        "INSERT INTO categories (id, user_id, name, sort_order) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(req.name.trim())
    .bind(sort_order)
    .fetch_one(&pool)
    .await?;

    Ok((axum::http::StatusCode::CREATED, Json(cat)))
}

pub async fn update_category(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(cat_id): Path<Uuid>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<Category>, AppError> {
    let existing = sqlx::query_as::<_, Category>(
        "SELECT * FROM categories WHERE id = $1 AND user_id = $2"
    )
    .bind(cat_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Category not found".into()))?;

    let name = req.name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.name);
    let sort_order = req.sort_order.unwrap_or(existing.sort_order);

    let cat = sqlx::query_as::<_, Category>(
        "UPDATE categories SET name = $1, sort_order = $2, updated_at = NOW() WHERE id = $3 AND user_id = $4 RETURNING *"
    )
    .bind(&name)
    .bind(sort_order)
    .bind(cat_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Category not found".into()))?;

    Ok(Json(cat))
}

// ── Favicon ──

#[derive(Deserialize)]
pub struct FaviconQuery {
    domain: String,
}

pub async fn fetch_favicon(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Query(q): Query<FaviconQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; SSPanel/1.0)")
        .build()
        .map_err(|e| AppError::Internal(format!("Failed to create HTTP client: {}", e)))?;

    // Try Google s2/favicons first, fall back to site /favicon.ico
    let urls = [
        format!("https://www.google.com/s2/favicons?domain={}&sz=64", q.domain),
        format!("https://{}/favicon.ico", q.domain),
    ];

    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(bytes) = resp.bytes().await {
                    if !bytes.is_empty() {
                        let url_path = save_favicon_to_disk(&pool, auth.user_id, &q.domain, &bytes).await?;
                        return Ok(Json(serde_json::json!({ "icon": url_path })));
                    }
                }
            }
            _ => continue,
        }
    }

    Ok(Json(serde_json::json!({ "icon": serde_json::Value::Null })))
}

pub async fn delete_category(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Path(cat_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM categories WHERE id = $1 AND user_id = $2"
    )
    .bind(cat_id)
    .bind(auth.user_id)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Category not found".into()));
    }

    Ok(axum::http::StatusCode::NO_CONTENT)
}

