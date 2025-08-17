mod delete;
mod get;
mod upload;
mod wopi;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::global::state::State;

use delete::*;
use get::*;
use upload::*;
use wopi::*;

pub fn routes() -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get_files))
        .routes(routes!(get_file_by_id))
        .routes(routes!(get_file_content_by_id))
        .routes(routes!(get_file_collabora_url))
        .routes(routes!(upload_file))
        .routes(routes!(delete_file))
        .routes(routes!(wopi_check_file_info))
        .routes(routes!(wopi_get_file_contents))
        .routes(routes!(wopi_put_file_contents))
}
