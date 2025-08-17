use axum::response::Response;

use crate::{
    global::{error::Error, response::JsonResponse, state::State},
    modules::users::models::{LoggedInUser, User},
};

#[utoipa::path(
    get,
    tag = "Users",
    path = "/users/me",
    responses(
        (status = 200, description = "Get profile successfully", body = User),
        (status = 401, description = "Unauthorized"),
    ),
    security(
        ("sessionToken" = [])
    )
)]
pub async fn profile(
    State { .. }: State,
    LoggedInUser { user, .. }: LoggedInUser,
) -> Result<Response, Error> {
    Ok(JsonResponse::ok("Get profile successfully", user))
}
