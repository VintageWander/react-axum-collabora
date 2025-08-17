use utoipa_axum::router::OpenApiRouter;

use crate::global::state::State;

mod auth;
mod files;
mod users;

pub fn routes() -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .merge(auth::routes())
        .merge(users::routes())
        .merge(files::routes())
}
