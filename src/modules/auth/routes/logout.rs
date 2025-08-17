use axum::response::Response;

use crate::{
    global::{error::Error, response::JsonResponse, state::State},
    modules::users::models::LoggedInUser,
};

#[utoipa::path(
    post,
    tag = "Auth",
    path = "/auth/logout",
    responses(
        (status = 200, description = "Logout successfully"),
        (status = 401, description = "Unauthorized"),
    ),
    security(
        ("sessionToken" = [])
    )
)]
pub async fn logout(
    State { db, .. }: State,
    LoggedInUser {
        user,
        session_token,
    }: LoggedInUser,
) -> Result<Response, Error> {
    sqlx::query!(
        "
            delete from sessions
            where user_id = $1
              and token = $2
        ",
        user.id,
        session_token
    )
    .execute(&db)
    .await?;

    Ok(JsonResponse::ok("Logout successfully", ()))
}
