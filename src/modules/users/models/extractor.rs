use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::CookieJar;
use serde::Deserialize;

use super::User;

use crate::global::{error::Error, state::State};

#[derive(Deserialize)]
pub struct LoggedInUser {
    pub user: User,
    pub session_token: String,
}

impl FromRequestParts<State> for LoggedInUser {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, state: &State) -> Result<Self, Self::Rejection> {
        let cookies = CookieJar::from_request_parts(parts, state).await.unwrap(); // The error is infallible
        let session_token = cookies
            .get("sessionToken")
            .map(|cookie| cookie.value().to_string())
            .ok_or(Error::Unauthorized)?;

        let user = sqlx::query_as!(
            User,
            "
                select
                    users.id,
                    users.name,
                    users.email,
                    users.created_at,
                    users.updated_at
                from users
                inner join sessions on users.id = sessions.user_id
                where sessions.token = $1
                limit 1
            ",
            session_token
        )
        .fetch_one(&state.db)
        .await
        .map_err(|_| Error::Unauthorized)?;

        Ok(LoggedInUser {
            user,
            session_token,
        })
    }
}

impl axum::extract::OptionalFromRequestParts<State> for LoggedInUser {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &State,
    ) -> Result<Option<Self>, Self::Rejection> {
        let user = <LoggedInUser as axum::extract::FromRequestParts<State>>::from_request_parts(
            parts, state,
        )
        .await
        .ok();
        Ok(user)
    }
}
