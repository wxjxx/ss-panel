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
        "INSERT INTO nav_items (id, user_id, category_id, title, url, icon, description, sort_order) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(req.category_id)
    .bind(req.title.trim())
    .bind(req.url.trim())
    .bind(req.icon)
    .bind(req.description)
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
    let description = req.description.or(existing.description);
    let category_id = req.category_id.or(existing.category_id);
    let sort_order = req.sort_order.unwrap_or(existing.sort_order);

    let item = sqlx::query_as::<_, NavItem>(
        "UPDATE nav_items SET title = $1, url = $2, icon = $3, description = $4, category_id = $5, sort_order = $6, updated_at = NOW() WHERE id = $7 AND user_id = $8 RETURNING *"
    )
    .bind(&title)
    .bind(&url)
    .bind(icon)
    .bind(description)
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
        "INSERT INTO categories (id, user_id, name, sort_order, tile_columns, tile_size) VALUES ($1, $2, $3, $4, $5, $6) RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(req.name.trim())
    .bind(sort_order)
    .bind(req.tile_columns)
    .bind(&req.tile_size)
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
    let tile_columns = req.tile_columns.or(existing.tile_columns);
    let tile_size = req.tile_size.or(existing.tile_size);

    let cat = sqlx::query_as::<_, Category>(
        "UPDATE categories SET name = $1, sort_order = $2, tile_columns = $3, tile_size = $4, updated_at = NOW() WHERE id = $5 AND user_id = $6 RETURNING *"
    )
    .bind(&name)
    .bind(sort_order)
    .bind(tile_columns)
    .bind(&tile_size)
    .bind(cat_id)
    .bind(auth.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Category not found".into()))?;

    Ok(Json(cat))
}

pub async fn reorder_categories(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<ReorderRequest>,
) -> Result<axum::http::StatusCode, AppError> {
    if req.items.is_empty() {
        return Ok(axum::http::StatusCode::OK);
    }

    let mut tx = pool.begin().await?;
    for entry in &req.items {
        sqlx::query(
            "UPDATE categories SET sort_order = $1, updated_at = NOW() WHERE id = $2 AND user_id = $3"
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

// ── Favicon ──

#[derive(Deserialize)]
pub struct FaviconQuery {
    domain: String,
    #[serde(default)]
    port: Option<u16>,
    #[serde(default)]
    scheme: Option<String>,
}

pub async fn fetch_favicon(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Query(q): Query<FaviconQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; SSPanel/1.0)")
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| AppError::Internal(format!("Failed to create HTTP client: {}", e)))?;

    // Construct host:port for /favicon.ico fallback
    let host_with_port = if let Some(port) = q.port {
        format!("{}:{}", q.domain, port)
    } else {
        q.domain.clone()
    };

    let scheme = q.scheme.as_deref().unwrap_or("https");

    // Try Google s2/favicons first, then site /favicon.ico over both schemes
    let urls = [
        format!("https://www.google.com/s2/favicons?domain={}&sz=64", q.domain),
        format!("{}://{}/favicon.ico", scheme, host_with_port),
        // Try the opposite scheme as a second fallback (for private HTTP services)
        if scheme == "https" {
            format!("http://{}/favicon.ico", host_with_port)
        } else {
            format!("https://{}/favicon.ico", host_with_port)
        },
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

// ── Page Meta (title + favicon) ──

#[derive(Deserialize)]
pub struct PageMetaQuery {
    url: String,
}

/// Extract attribute value from an HTML tag snippet. Handles double-quoted,
/// single-quoted, and unquoted values.
fn extract_attr(tag: &str, attr_name: &str) -> Option<String> {
    let lower = tag.to_lowercase();
    let patterns = [
        format!("{}=\"", attr_name),
        format!("{}='", attr_name),
        format!("{}=", attr_name),
    ];
    for pat in &patterns {
        if let Some(start) = lower.find(pat) {
            let value_start = start + pat.len();
            let rest = &lower[value_start..];
            let end = if pat.ends_with('"') {
                rest.find('"')
            } else if pat.ends_with('\'') {
                rest.find('\'')
            } else {
                rest.find(|c: char| c.is_whitespace() || c == '>')
            };
            if let Some(end) = end {
                return Some(tag[value_start..value_start + end].to_string());
            }
        }
    }
    None
}

/// Extract favicon URLs from page HTML by scanning for `<link>` tags with
/// `rel="icon"`, `rel="shortcut icon"`, or `rel="apple-touch-icon"`.
fn extract_icon_urls(html: &str, base_url: &url::Url) -> Vec<String> {
    let lower = html.to_lowercase();
    let mut urls = Vec::new();
    let mut pos = 0usize;

    while let Some(link_start) = lower[pos..].find("<link") {
        let abs_start = pos + link_start;
        let tag_end = lower[abs_start..]
            .find('>')
            .map(|i| abs_start + i)
            .unwrap_or(lower.len());
        let tag = &lower[abs_start..=tag_end];

        let has_icon_rel = tag.contains("rel=\"icon\"")
            || tag.contains("rel='icon'")
            || tag.contains("rel=\"shortcut icon\"")
            || tag.contains("rel='shortcut icon'")
            || tag.contains("rel=\"apple-touch-icon\"")
            || tag.contains("rel='apple-touch-icon'");

        if has_icon_rel {
            if let Some(href) = extract_attr(tag, "href") {
                // Resolve relative URLs
                if let Ok(full_url) = base_url.join(&href) {
                    urls.push(full_url.to_string());
                } else if href.starts_with("http") {
                    urls.push(href);
                }
            }
        }

        pos = abs_start + 1;
    }

    urls
}

pub async fn fetch_page_meta(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Query(q): Query<PageMetaQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; SSPanel/1.0)")
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| AppError::Internal(format!("Failed to create HTTP client: {}", e)))?;

    let parsed = url::Url::parse(&q.url).map_err(|_| AppError::Validation("Invalid URL".into()))?;
    let domain = parsed.host_str().unwrap_or(&q.url).to_string();
    let host_with_port = if let Some(port) = parsed.port() {
        format!("{}:{}", domain, port)
    } else {
        domain.clone()
    };

    let mut title = String::new();
    let mut icon: Option<String> = None;
    let mut html_icon_urls: Vec<String> = Vec::new();

    // Fetch page HTML — extract title and icon links
    match client.get(&q.url).send().await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(html) = resp.text().await {
                // Title
                let lower = html.to_lowercase();
                if let Some(start) = lower.find("<title") {
                    let after = &lower[start..];
                    if let Some(close) = after.find('>') {
                        let content_start = start + close + 1;
                        if let Some(end) = lower[content_start..].find("</title>") {
                            title = html[content_start..content_start + end].trim().to_string();
                        }
                    }
                }
                // Icon links from HTML
                html_icon_urls = extract_icon_urls(&html, &parsed);
            }
        }
        _ => {}
    }

    // Try icon URLs from HTML <link> tags first
    for icon_url in &html_icon_urls {
        match client.get(icon_url).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(bytes) = resp.bytes().await {
                    if !bytes.is_empty() {
                        match save_favicon_to_disk(&pool, auth.user_id, &domain, &bytes).await {
                            Ok(url_path) => { icon = Some(url_path); break; }
                            Err(_) => continue,
                        }
                    }
                }
            }
            _ => continue,
        }
    }

    // Fallback: Google favicons service and /favicon.ico
    if icon.is_none() {
        let favicon_urls = [
            format!("https://www.google.com/s2/favicons?domain={}&sz=64", domain),
            format!("{}://{}/favicon.ico", parsed.scheme(), host_with_port),
        ];

        for fav_url in &favicon_urls {
            match client.get(fav_url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(bytes) = resp.bytes().await {
                        if !bytes.is_empty() {
                            match save_favicon_to_disk(&pool, auth.user_id, &domain, &bytes).await {
                                Ok(url_path) => { icon = Some(url_path); break; }
                                Err(_) => continue,
                            }
                        }
                    }
                }
                _ => continue,
            }
        }
    }

    Ok(Json(serde_json::json!({ "title": title, "icon": icon })))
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

