use serde::Deserialize;
use ts_rs::TS;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../src/modules/auth/models/")]
pub struct Register {
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}
