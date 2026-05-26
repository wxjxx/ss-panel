use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateItemRequest {
    pub title: String,
    pub url: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub sort_order: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateItemRequest {
    pub title: Option<String>,
    pub url: Option<String>,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub sort_order: Option<i32>,
}

#[derive(Deserialize)]
pub struct ReorderRequest {
    pub items: Vec<ReorderEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderEntry {
    pub id: Uuid,
    pub sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryRequest {
    pub name: String,
    pub sort_order: Option<i32>,
    pub tile_columns: Option<i32>,
    pub tile_size: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryRequest {
    pub name: Option<String>,
    pub sort_order: Option<i32>,
    pub tile_columns: Option<i32>,
    pub tile_size: Option<String>,
}

#[derive(Deserialize)]
pub struct ItemQuery {
    pub category: Option<Uuid>,
    pub search: Option<String>,
}
