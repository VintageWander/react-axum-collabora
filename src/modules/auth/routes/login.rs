use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use time::Duration;

use crate::{
    global::{
        error::Error,
        response::JsonResponse,
        state::{Json, State},
    },
    modules::auth::{models::Login, utils::generate_token},
};

#[utoipa::path(
    post,
    tag = "Auth",
    path = "/auth/login",
    request_body = Login,
    responses(
        (status = 200, description = "Login successfully", body = JsonResponse<String>),
        (status = 400, description = "Invalid email or password"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn login(
    State { db, domain, .. }: State,
    cookie_jar: CookieJar,
    Json(Login { email, password }): Json<Login>,
) -> Result<Response, Error> {
    let mut tx = db.begin().await?;

    let user_record = sqlx::query!(
        "
            select id, password
            from users
            where email = $1
        ",
        email,
    )
    .fetch_one(&mut *tx)
    .await?;

    let password_hash = PasswordHash::new(&user_record.password)
        .map_err(|_| Error::InternalServer("Invalid password hash".into()))?;

    Argon2::default()
        .verify_password(password.as_bytes(), &password_hash)
        .map_err(|_| Error::BadRequest("Invalid password"))?;

    let session_token = generate_token(64);

    let session_expires_at = (chrono::Utc::now() + chrono::Duration::days(7)).timestamp_millis();

    sqlx::query!(
        "
            insert into sessions
                (user_id, token, expires_at)
            values
                ($1, $2, $3)
        ",
        user_record.id,
        session_token,
        session_expires_at,
    )
    .execute(&mut *tx)
    .await?;

    sqlx::query!(
        "
            delete from sessions
            where user_id = $1
              and expires_at < timestamp_now()
        ",
        user_record.id,
    )
    .execute(&mut *tx)
    .await?;

    let session_cookie = Cookie::build(("sessionToken", session_token))
        .secure(true)
        .http_only(true)
        .max_age(Duration::days(7))
        .same_site(SameSite::Lax)
        .domain(domain.to_string())
        .path("/")
        .build();

    tx.commit().await?;

    Ok((
        cookie_jar.add(session_cookie),
        JsonResponse::ok("Login successfully", ()),
    )
        .into_response())
}
