use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use ts_rs::TS;
use utoipa::ToSchema;

/// Json Response
#[derive(Debug, Serialize, ToSchema, TS)]
#[ts(export, export_to = "../src/global/types/")]
pub struct JsonResponse<T = String> {
    /// Code
    #[serde(with = "http_serde::status_code")]
    #[schema(example = "200", value_type = u16)]
    #[ts(as = "u16")]
    pub code: StatusCode,
    /// Message
    #[schema(example = "Message")]
    pub message: String,
    /// Data
    pub data: Option<T>,
}

impl JsonResponse {
    pub fn init<T: Serialize>(
        code: StatusCode,
        message: impl ToString,
        data: Option<T>,
    ) -> Response {
        (
            code,
            Json(JsonResponse {
                code,
                message: message.to_string(),
                data,
            }),
        )
            .into_response()
    }

    pub fn ok<T: Serialize>(message: impl ToString, data: T) -> Response {
        JsonResponse::init(StatusCode::OK, message, Some(data))
    }

    #[allow(dead_code)]
    pub fn created<T: Serialize>(message: impl ToString, data: T) -> Response {
        JsonResponse::init(StatusCode::CREATED, message, Some(data))
    }

    #[allow(dead_code)]
    pub fn unauthorized(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::UNAUTHORIZED, message, None::<String>)
    }

    #[allow(dead_code)]
    pub fn forbidden(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::FORBIDDEN, message, None::<String>)
    }

    pub fn conflict(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::CONFLICT, message, None::<String>)
    }

    pub fn bad_request(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::BAD_REQUEST, message, None::<String>)
    }

    pub fn not_found(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::NOT_FOUND, message, None::<String>)
    }

    pub fn internal_error(message: impl ToString) -> Response {
        JsonResponse::init(StatusCode::INTERNAL_SERVER_ERROR, message, None::<String>)
    }
}
