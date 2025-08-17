use axum::{
    body::Body,
    extract::Path,
    response::{AppendHeaders, IntoResponse, Response},
};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use tokio_util::io::ReaderStream;
use tracing::info;
use uuid::Uuid;

use crate::{
    global::{error::Error, response::JsonResponse, state::State},
    modules::{files::models::File, users::models::LoggedInUser},
};

#[utoipa::path(
    get,
    tag = "Files",
    path = "/files",
    responses(
        (status = 200, description = "Files fetched successfully", body = JsonResponse<Vec<File>>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_files(
    State { db, .. }: State,
    LoggedInUser { user, .. }: LoggedInUser,
) -> Result<Response, Error> {
    let files = sqlx::query_as!(
        File,
        "
            select * from files
            where user_id = $1
        ",
        user.id
    )
    .fetch_all(&db)
    .await?;

    Ok(JsonResponse::ok("Files fetched successfully", files))
}

#[utoipa::path(
    get,
    tag = "Files",
    path = "/files/{file_id}",
    responses(
        (status = 200, description = "File fetched successfully", body = JsonResponse<File>),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_file_by_id(
    State { db, .. }: State,
    Path(file_id): Path<Uuid>,
    LoggedInUser { user, .. }: LoggedInUser,
) -> Result<Response, Error> {
    let file = sqlx::query_as!(
        File,
        "
            select * from files
            where id = $1
              and user_id = $2
        ",
        file_id,
        user.id
    )
    .fetch_one(&db)
    .await?;

    Ok(JsonResponse::ok("File fetched successfully", file))
}

#[utoipa::path(
    get,
    tag = "Files",
    path = "/files/{file_id}/contents",
    responses(
        (status = 200, description = "File content fetched successfully", body = JsonResponse<Vec<u8>>),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("sessionToken" = [])
    )
)]
pub async fn get_file_content_by_id(
    State { db, minio, .. }: State,
    Path(file_id): Path<Uuid>,
    LoggedInUser { user, .. }: LoggedInUser,
) -> Result<Response, Error> {
    let file = sqlx::query_as!(
        File,
        "select * from files where id = $1 and user_id = $2",
        file_id,
        user.id
    )
    .fetch_one(&db)
    .await?;

    let object = minio.get_object(&file.id.to_string()).await?;

    let content_type = file.mime;

    let extension = file.extension;

    let content_length = file.size;

    let stream = ReaderStream::new(object.body.into_async_read());
    let body = Body::from_stream(stream);

    Ok((
        AppendHeaders([
            (CONTENT_TYPE, content_type.to_string()),
            (CONTENT_LENGTH, content_length.to_string()),
            (
                CONTENT_DISPOSITION,
                format!("inline; filename=\"{}.{}\"", file.name, extension),
            ),
        ]),
        body,
    )
        .into_response())
}

#[utoipa::path(
    get,
    tag = "Files",
    path = "/files/{file_id}/collabora",
    responses(
        (status = 200, description = "File collabora URL fetched successfully", body = JsonResponse<String>),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("sessionToken" = [])
    )
)]
pub async fn get_file_collabora_url(
    State { db, collabora, .. }: State,
    Path(file_id): Path<Uuid>,
    LoggedInUser { session_token, .. }: LoggedInUser,
) -> Result<Response, Error> {
    let file = sqlx::query_as!(File, "select * from files where id = $1", file_id)
        .fetch_one(&db)
        .await?;

    let url = collabora
        .generate_collabora_url(&file.extension, &session_token, format!("/files/{file_id}"))
        .await?;

    info!("url: {}", url);

    Ok(JsonResponse::ok(
        "File collabora URL fetched successfully",
        url,
    ))
}
