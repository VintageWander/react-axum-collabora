use axum::{extract::Path, response::Response};
use uuid::Uuid;

use crate::{
    global::{error::Error, response::JsonResponse, state::State},
    modules::users::models::LoggedInUser,
};

#[utoipa::path(
    delete,
    tag = "Files",
    path = "/files/{file_id}",
    responses(
        (status = 200, description = "File deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "File not found"),
        (status = 500, description = "Internal server error"),
    ),
    security(
        ("sessionToken" = [])
    )
)]

pub async fn delete_file(
    State { db, minio, .. }: State,
    Path(file_id): Path<Uuid>,
    LoggedInUser { user, .. }: LoggedInUser,
) -> Result<Response, Error> {
    minio.delete_object(&file_id.to_string()).await?;

    sqlx::query!(
        "
            delete from files
            where id = $1
              and user_id = $2
        ",
        file_id,
        user.id
    )
    .execute(&db)
    .await?;

    Ok(JsonResponse::ok("File deleted successfully", ()))
}
