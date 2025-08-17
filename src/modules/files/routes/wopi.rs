use axum::{
    Json,
    extract::{Path, Query},
};
use reqwest::StatusCode;
use uuid::Uuid;

use crate::{
    global::{
        libraries::collabora::{CheckFileInfo, TokenQuery},
        state::{AxumBytes, State},
    },
    modules::users::models::User,
};

#[utoipa::path(
    get,
    tag = "Files",
    path = "/wopi/files/{file_id}",
    responses(
        (status = 200, description = "File info fetched successfully", body = CheckFileInfo),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn wopi_check_file_info(
    State { db, .. }: State,
    Path(file_id): Path<Uuid>,
    Query(TokenQuery { access_token }): Query<TokenQuery>,
) -> Result<Json<CheckFileInfo>, StatusCode> {
    let current_user = sqlx::query_as!(
        User,
        "
            select
                id, name, email, created_at, updated_at
            from users
            where id = (
                select user_id from sessions
                where token = $1
                limit 1
            )
        ",
        access_token
    )
    .fetch_one(&db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    let file = sqlx::query!(
        "
            select
                f.name as file_name,
                f.user_id as file_owner,
                f.size as file_size
             from files f
            inner join users u on f.user_id = u.id
            where f.id = $1
        ",
        file_id,
    )
    .fetch_one(&db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    let response = CheckFileInfo {
        base_file_name: file.file_name,
        owner_id: file.file_owner.to_string(),
        user_id: current_user.id.to_string(),
        size: file.file_size,
        user_can_write: true,
        user_friendly_name: current_user.name,
    };

    Ok(Json(response))
}

#[utoipa::path(
    get,
    tag = "Files",
    path = "/wopi/files/{file_id}/contents",
    responses(
        (status = 200, description = "File contents fetched successfully", body = Vec<u8>),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn wopi_get_file_contents(
    State { db, minio, .. }: State,
    Path(file_id): Path<Uuid>,
    // Query(TokenQuery { access_token }): Query<TokenQuery>,
) -> Result<Vec<u8>, StatusCode> {
    let file_id = sqlx::query_scalar!(
        "
            select id from files
            where id = $1
        ",
        file_id,
    )
    .fetch_one(&db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    let file_content = minio
        .get_object(&file_id.to_string())
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    let bytes = file_content
        .body
        .collect()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_bytes()
        .to_vec();

    Ok(bytes)
}

#[utoipa::path(
    post,
    tag = "Files",
    path = "/wopi/files/{file_id}/contents",
    responses(
        (status = 200, description = "File contents uploaded successfully"),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn wopi_put_file_contents(
    State { db, minio, .. }: State,
    Path(file_id): Path<Uuid>,
    // Query(TokenQuery { access_token }): Query<TokenQuery>,
    AxumBytes(bytes): AxumBytes,
) -> Result<StatusCode, StatusCode> {
    let file = sqlx::query!(
        "
            select id, mime from files
            where id = $1
        ",
        file_id,
    )
    .fetch_one(&db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    minio
        .upload_object(&file.id.to_string(), Some(file.mime), bytes)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}
