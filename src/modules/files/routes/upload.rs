use axum::{extract::Multipart, response::Response};
use uuid::Uuid;

use crate::{
    global::{error::Error, libraries::minio::CHUNK_SIZE, response::JsonResponse, state::State},
    modules::users::models::LoggedInUser,
};

#[utoipa::path(
    post,
    tag = "Files",
    path = "/files",
    request_body = [u8],
    responses(
        (status = 201, description = "Files uploaded successfully", body = JsonResponse<String>),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("sessionToken" = [])
    )
)]
pub async fn upload_file(
    State {
        db,
        backend_url,
        minio,
        ..
    }: State,
    LoggedInUser { user, .. }: LoggedInUser,
    mut multipart: Multipart,
) -> Result<Response, Error> {
    let mut tx = db.begin().await?;

    while let Some(mut field) = multipart.next_field().await? {
        let file_id = Uuid::new_v4();
        let file_id_string = file_id.to_string();

        let file_mime = field.content_type().map(|c| c.to_string());

        // Start multipart upload
        let upload_id = minio
            .start_multipart_upload(&file_id_string, file_mime)
            .await?;

        // Upload parts
        let mut completed_parts = vec![];
        let mut parts_buffer = Vec::with_capacity(CHUNK_SIZE);
        let mut part_number = 1;

        while let Some(bytes) = field.chunk().await? {
            if bytes.is_empty() {
                continue;
            }

            parts_buffer.extend_from_slice(&bytes);

            while parts_buffer.len() >= CHUNK_SIZE {
                let bytes_to_upload = parts_buffer.drain(..CHUNK_SIZE).collect();

                let upload_part = minio
                    .upload_part(&file_id_string, &upload_id, part_number, bytes_to_upload)
                    .await?;

                completed_parts.push(upload_part);
                part_number += 1;
            }
        }

        if !parts_buffer.is_empty() {
            // Send the last part
            let upload_part = minio
                .upload_part(&file_id_string, &upload_id, part_number, parts_buffer)
                .await?;

            completed_parts.push(upload_part);
        }

        minio
            .complete_multipart_upload(&file_id_string, &upload_id, completed_parts)
            .await?;

        // Get file info after upload
        let file_info = minio.get_object(&file_id_string).await?;

        // Get file size
        let file_size = file_info
            .content_length()
            .ok_or(Error::BadRequest("File size is required"))?;

        // Get file name and extension
        let file_name = field
            .file_name()
            .ok_or(Error::BadRequest("File name is required"))?
            .to_string();

        let file_extension = file_name
            .split('.')
            .next_back()
            .ok_or(Error::BadRequest("File extension is required"))?;

        let file_mime = file_info
            .content_type()
            .ok_or(Error::InternalServer("Missing file mime".into()))?;

        let file_url = format!("{backend_url}/files/{file_id_string}/contents");

        // Insert file into database
        sqlx::query!(
            "
                insert into files
                    (id, user_id, name, size, mime, url, extension)
                values
                    ($1, $2, $3, $4, $5, $6, $7)
                returning *
            ",
            file_id,        // $1
            user.id,        // $2
            file_name,      // $3
            file_size,      // $4
            file_mime,      // $5
            file_url,       // $6
            file_extension, // $7
        )
        .fetch_one(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(JsonResponse::created("Files uploaded successfully", ()))
}
