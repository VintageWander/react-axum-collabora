use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../src/modules/files/models/")]
pub struct File {
    /// File ID
    pub id: Uuid,
    /// File user ID
    pub user_id: Uuid,
    /// File name
    pub name: String,
    /// File size
    pub size: i64,
    /// File mime
    pub mime: String,
    /// File extension
    pub extension: String,
    /// File url
    pub url: String,
    /// File created at
    pub created_at: i64,
    /// File updated at
    pub updated_at: i64,
}

fn __sql_test() {
    let _ = sqlx::query_as!(File, "select * from files limit 1");
}
