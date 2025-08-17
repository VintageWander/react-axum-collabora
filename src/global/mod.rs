use std::{net::SocketAddr, sync::Arc};

use axum::{extract::DefaultBodyLimit, http::HeaderValue};
use reqwest::{
    Method,
    header::{
        ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
        AUTHORIZATION, CONTENT_TYPE, ORIGIN,
    },
};
use tower_http::cors::CorsLayer;
use tracing::info;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    global::{
        env::Config,
        libraries::{
            collabora::Collabora,
            database::connect_db,
            http::{extract_domain, new_http_client},
            minio::Minio,
        },
        openapi::ApiDoc,
        state::State,
    },
    modules,
};

mod env;
pub mod error;
pub mod libraries;
mod openapi;
pub mod response;
pub mod state;

pub async fn start_server() {
    let config = Config::load().await;

    let http_client = new_http_client(&config.frontend_url);

    let database = connect_db(&config.database_url).await;

    let minio = Minio::init(
        &config.s3_access_key,
        &config.s3_secret_key,
        config.s3_use_path_style,
        config.s3_endpoint_url.as_deref(),
        config.s3_region,
        &config.s3_bucket_name,
    )
    .await;

    let collabora = Collabora::new(
        &config.collabora_url,
        &config.backend_url,
        http_client.clone(),
    );

    let domain = match extract_domain(&config.backend_url)
        .expect("Failed to extract domain from URL")
        .as_str()
    {
        "localhost" => "".into(),
        domain => format!(".{domain}"),
    };

    let state = State {
        db: database,
        domain: Arc::new(domain),
        backend_url: config.backend_url.clone(),
        minio: Arc::new(minio),
        collabora: Arc::new(collabora),
    };

    // Setup routing and OpenAPI docs
    let (router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(modules::routes())
        .with_state(state)
        // Setup limit 500MB
        .layer(DefaultBodyLimit::max(500 * 1024 * 1024))
        // Setup CORS
        .layer(
            CorsLayer::new()
                .allow_origin(config.frontend_url.as_str().parse::<HeaderValue>().unwrap())
                .allow_credentials(true)
                .allow_headers([
                    ORIGIN,
                    CONTENT_TYPE,
                    AUTHORIZATION,
                    ACCESS_CONTROL_ALLOW_ORIGIN,
                    ACCESS_CONTROL_ALLOW_HEADERS,
                    ACCESS_CONTROL_ALLOW_METHODS,
                ])
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::DELETE,
                    Method::OPTIONS,
                ]),
        )
        .split_for_parts();

    // Mount Swagger to the routing
    let router = router.merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi));

    let url = config.backend_url.clone();

    info!("Server started on {url}");
    info!("Documentation is on {url}/docs");

    let socket_addr: SocketAddr = format!("[::]:{}", config.port).parse().unwrap();

    match config.tls_config.clone() {
        Some(tls_config) => {
            axum_server::bind_rustls(socket_addr, tls_config)
                .serve(router.into_make_service())
                .await
        }
        None => {
            axum_server::bind(socket_addr)
                .serve(router.into_make_service())
                .await
        }
    }
    .expect("Cannot start server")
}
