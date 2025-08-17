use axum::response::IntoResponse;
use sqlx::error::ErrorKind;
use tracing::error;
use validator::{ValidationError, ValidationErrors};

use crate::global::response::JsonResponse;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // Common errors
    #[error("Database error: {0:#?}")]
    Database(#[from] sqlx::Error),

    // Reqwest errors
    #[error("Reqwest error: {0}")]
    Reqwest(#[from] reqwest::Error),

    // Web errors
    #[error("Not found")]
    NotFound,

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Bad request: {0}")]
    BadRequest(&'static str),

    #[error("Internal server error: {0}")]
    InternalServer(String),

    // Validation errors
    #[error("Invalid data provided in request: {0:#?}")]
    InvalidData(#[from] ValidationErrors),

    // Request rejections
    #[error("Invalid or missing header: {0:#?}")]
    Header(#[from] axum_extra::typed_header::TypedHeaderRejection),

    #[error("Invalid request body: {0:#?}")]
    Json(#[from] axum::extract::rejection::JsonRejection),

    #[error("Invalid query: {0:#?}")]
    Query(#[from] axum::extract::rejection::QueryRejection),

    #[error("Invalid path: {0:#?}")]
    Path(#[from] axum::extract::rejection::PathRejection),

    #[error("Multipart error: {0}")]
    Multipart(#[from] axum::extract::multipart::MultipartError),

    // S3 errors
    #[error("AWS SDK S3 Client error: {0}")]
    S3(String),

    #[error("AWS SDK S3 ByteStream error: {0}")]
    S3ByteStream(#[from] aws_sdk_s3::primitives::ByteStreamError),
}

impl<T> From<aws_sdk_s3::error::SdkError<T>> for Error
where
    T: std::error::Error + Send + Sync + 'static,
{
    fn from(err: aws_sdk_s3::error::SdkError<T>) -> Self {
        Error::S3(err.to_string())
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let internal_server_error = JsonResponse::internal_error("Something wrong happened");

        match self {
            // Common errors
            Error::Database(e) => {
                error!("Database error: {:#?}", e.to_string());
                match e {
                    sqlx::Error::RowNotFound => JsonResponse::not_found(
                        "The resource that you're looking for is not available",
                    ),
                    sqlx::Error::ColumnNotFound(e) => {
                        error!("Column not found: {:#?}", e);
                        JsonResponse::not_found(
                            "The resource that you're looking for is not available",
                        )
                    }
                    sqlx::Error::Database(db_err) => match db_err.kind() {
                        ErrorKind::UniqueViolation => JsonResponse::conflict(
                            "The resource that you're trying to create is already available",
                        ),
                        ErrorKind::NotNullViolation => {
                            JsonResponse::forbidden("The action you're doing is not permitted")
                        }
                        ErrorKind::CheckViolation => JsonResponse::bad_request(
                            "The resource that you're trying to create has invalid fields provided",
                        ),
                        _ => internal_server_error,
                    },
                    sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
                        error!("Failed to connect to the database");
                        internal_server_error
                    }
                    _ => internal_server_error,
                }
            }

            // Reqwest errors
            Error::Reqwest(e) => {
                error!("Reqwest error: {e}");
                JsonResponse::internal_error("There's something wrong with the request")
            }

            // Web errors
            Error::NotFound => {
                JsonResponse::not_found("The resource that you're looking for is not available")
            }

            Error::Unauthorized => JsonResponse::unauthorized("You're unauthorized, please login"),

            Error::BadRequest(e) => JsonResponse::bad_request(format!("Bad request: {e}")),

            Error::InternalServer(e) => {
                error!("Internal server error: {e}");
                JsonResponse::internal_error("Internal server error")
            }

            // Validation
            Error::InvalidData(e) => {
                let error = print_validation_errors(e);
                error!("Invalid data provided in request: {:#?}", error);
                JsonResponse::bad_request(format!("Invalid data provided in request: {error}"))
            }

            // Request Rejections
            Error::Header(err) => {
                error!("Header rejection: {err:#?}");
                JsonResponse::unauthorized("You're unauthorized, please login")
            }
            Error::Json(err) => {
                error!("Json rejection: {err:#?}");
                JsonResponse::bad_request(format!(
                    "The request body provided is invalid and cannot be processed: {}",
                    err.body_text() // .split_off(SERDE_ERROR_CUTOFF_INDEX)
                ))
            }
            Error::Query(err) => {
                error!("Query rejection: {err:#?}");
                JsonResponse::bad_request(format!(
                    "The query provided is invalid and cannot be processed: {}",
                    err.body_text() // .split_off(SERDE_ERROR_CUTOFF_INDEX)
                ))
            }
            Error::Path(err) => {
                error!("Path rejection: {err:#?}");
                JsonResponse::bad_request(format!(
                    "The path provided is invalid and cannot be processed: {}",
                    err.body_text() // .split_off(SERDE_ERROR_CUTOFF_INDEX)
                ))
            }
            Error::Multipart(e) => {
                error!("Multipart error: {e}");
                JsonResponse::internal_error("Failed to process multipart request")
            }

            // S3 errors
            Error::S3(e) => {
                error!("S3 error: {e}");
                JsonResponse::internal_error(format!("S3 error: {e}"))
            }

            Error::S3ByteStream(e) => {
                error!("S3 ByteStream error: {e}");
                JsonResponse::internal_error("There's something wrong with the file storage")
            }
        }
    }
}

#[allow(dead_code)]
pub fn emit_validation_error(field_name: &'static str, message: String) -> Error {
    let mut errors = ValidationErrors::new();
    errors.add(
        field_name,
        ValidationError::new("").with_message(std::borrow::Cow::Owned(message)),
    );

    Error::InvalidData(errors)
}

fn print_validation_errors(errors: ValidationErrors) -> String {
    errors
        .field_errors()
        .into_values()
        .map(|errors| {
            errors
                .iter()
                .flat_map(|error| error.message.clone())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .collect::<Vec<_>>()
        .join(", ")
}
