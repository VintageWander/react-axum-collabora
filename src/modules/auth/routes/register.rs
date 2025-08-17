use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use axum::response::Response;

use crate::{
    global::{
        error::Error,
        response::JsonResponse,
        state::{Json, State},
    },
    modules::auth::models::Register,
};

#[utoipa::path(
    post,
    tag = "Auth",
    path = "/auth/register",
    request_body = Register,
    responses(
        (status = 201, description = "Register successful", body = JsonResponse<String>),
        (status = 400, description = "Bad request", body = JsonResponse<String>),
        (status = 500, description = "Internal server error", body = JsonResponse<String>),
    )
)]
pub async fn register(
    State { db, .. }: State,
    Json(Register {
        name,
        email,
        password,
        confirm_password,
    }): Json<Register>,
) -> Result<Response, Error> {
    if password != confirm_password {
        return Err(Error::BadRequest(
            "Password and confirm password do not match",
        ));
    }

    let salt = SaltString::generate(&mut OsRng);

    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| Error::InternalServer("Failed to hash password".into()))?
        .to_string();

    let user_id = sqlx::query_scalar!(
        "
            insert into users
                (name, email, password)
            values
                ($1, $2, $3)
            returning id
        ",
        name,
        email,
        password_hash,
    )
    .fetch_one(&db)
    .await?;

    Ok(JsonResponse::created("Register successful", user_id))
}
