use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::request::Parts,
};
use std::sync::Arc;
use utoipa::ToSchema;

use serde::Deserialize;
use sqlx::PgPool;
use validator::Validate;

use crate::global::{
    error::Error,
    libraries::{collabora::Collabora, minio::Minio},
};

#[derive(Clone)]
pub struct State {
    // PgPool is Arc<PoolInner<DB>>
    pub db: PgPool,
    pub domain: Arc<String>,
    pub backend_url: Arc<String>,
    pub minio: Arc<Minio>,
    pub collabora: Arc<Collabora>,
}

// Create a custom extractor for our State, so we can destructure in it routes
impl FromRequestParts<State> for State {
    type Rejection = Error;
    async fn from_request_parts(parts: &mut Parts, state: &State) -> Result<Self, Self::Rejection> {
        let state = axum::extract::State::from_request_parts(parts, state)
            .await
            .unwrap();
        Ok(state.0)
    }
}

// Create a custom Json extractor that does validations automatically. wraps around the built-in Json extrator
pub struct Json<T: for<'a> Deserialize<'a> + Validate>(pub T);

impl<T: for<'a> Deserialize<'a> + Validate> FromRequest<State> for Json<T> {
    type Rejection = Error;
    async fn from_request(req: Request, state: &State) -> Result<Self, Self::Rejection> {
        let axum::extract::Json(req) = axum::extract::Json::<T>::from_request(req, state).await?;
        req.validate()?;
        Ok(Json(req))
    }
}

// Same thing for Query
pub struct Query<T: for<'a> Deserialize<'a> + Validate>(pub T);

impl<T: for<'a> Deserialize<'a> + Validate> FromRequestParts<State> for Query<T> {
    type Rejection = Error;
    async fn from_request_parts(parts: &mut Parts, state: &State) -> Result<Self, Self::Rejection> {
        let axum::extract::Query(req) =
            axum::extract::Query::<T>::from_request_parts(parts, state).await?;
        req.validate()?;
        Ok(Query(req))
    }
}

// Wrapper for axum::body::Bytes
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AxumBytes(pub Vec<u8>);

impl FromRequest<State> for AxumBytes {
    type Rejection = Error;
    async fn from_request(req: Request, state: &State) -> Result<Self, Self::Rejection> {
        let bytes = axum::body::Bytes::from_request(req, state).await.unwrap();
        Ok(AxumBytes(bytes.to_vec()))
    }
}
