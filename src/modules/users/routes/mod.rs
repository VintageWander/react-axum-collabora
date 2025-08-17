mod profile;

use profile::*;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::global::state::State;

pub fn routes() -> OpenApiRouter<State> {
    OpenApiRouter::new().routes(routes!(profile))
}
