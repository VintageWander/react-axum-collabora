mod login;
mod logout;
mod register;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::global::state::State;

use login::*;
use logout::*;
use register::*;

pub fn routes() -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(login))
        .routes(routes!(logout))
}
