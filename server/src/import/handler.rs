use axum::{extract::State, Extension, Json};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub categories: i32,
    pub items: i32,
}

use crate::auth::middleware::AuthUser;
use crate::error::AppError;
use crate::nav::model::{Category, NavItem};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportData {
    pub categories: Vec<Category>,
    pub items: Vec<NavItem>,
}

pub async fn export_all(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<ExportData>, AppError> {
    let categories = sqlx::query_as::<_, Category>(
        "SELECT * FROM categories WHERE user_id = $1 ORDER BY sort_order"
    )
    .bind(auth.user_id)
    .fetch_all(&pool)
    .await?;

    let items = sqlx::query_as::<_, NavItem>(
        "SELECT * FROM nav_items WHERE user_id = $1 ORDER BY sort_order"
    )
    .bind(auth.user_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(ExportData { categories, items }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPayload {
    pub categories: Vec<ImportCategory>,
    pub items: Vec<ImportItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCategory {
    pub id: Option<Uuid>,
    pub name: String,
    pub sort_order: i32,
    pub tile_columns: Option<i32>,
    pub tile_size: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportItem {
    pub title: String,
    pub url: String,
    pub icon: Option<String>,
    pub category_id: Option<Uuid>,
    pub sort_order: i32,
}

pub async fn import_all(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Json(payload): Json<ImportPayload>,
) -> Result<Json<ImportResult>, AppError> {
    let mut tx = pool.begin().await?;

    let mut category_count = 0i32;
    for cat in &payload.categories {
        if cat.name.trim().is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO categories (id, user_id, name, sort_order, tile_columns, tile_size) VALUES ($1, $2, $3, $4, $5, $6)"
        )
        .bind(cat.id.unwrap_or_else(Uuid::new_v4))
        .bind(auth.user_id)
        .bind(cat.name.trim())
        .bind(cat.sort_order)
        .bind(cat.tile_columns)
        .bind(&cat.tile_size)
        .execute(&mut *tx)
        .await?;
        category_count += 1;
    }

    let mut item_count = 0i32;
    for item in &payload.items {
        if item.title.trim().is_empty() || item.url.trim().is_empty() {
            continue;
        }
        sqlx::query(
            "INSERT INTO nav_items (id, user_id, title, url, icon, category_id, sort_order) VALUES ($1, $2, $3, $4, $5, $6, $7)"
        )
        .bind(Uuid::new_v4())
        .bind(auth.user_id)
        .bind(item.title.trim())
        .bind(item.url.trim())
        .bind(&item.icon)
        .bind(item.category_id)
        .bind(item.sort_order)
        .execute(&mut *tx)
        .await?;
        item_count += 1;
    }

    tx.commit().await?;

    Ok(Json(ImportResult {
        categories: category_count,
        items: item_count,
    }))
}
