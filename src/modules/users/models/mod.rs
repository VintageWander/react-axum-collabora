mod extractor;

pub use extractor::*;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../src/modules/users/models/")]
pub struct User {
    /// User ID
    pub id: Uuid,
    /// User name
    pub name: String,
    /// User email
    pub email: String,
    /// User created at
    pub created_at: i64,
    /// User updated at
    pub updated_at: i64,
}

fn __sql_test() {
    let _ = sqlx::query_as!(
        User,
        "select id, name, email, created_at, updated_at from users limit 1"
    );
}
