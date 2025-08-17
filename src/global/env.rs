use std::sync::Arc;

use aws_config::Region;
use axum_server::tls_rustls::RustlsConfig;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Env {
    /// Database
    database_url: String,

    /// Collabora
    collabora_url: String,

    /// Backend
    backend_host: String,
    backend_port: Option<u16>,
    frontend_url: String,

    /// HTTPS support
    https: bool,
    tls_cert_path: Option<String>,
    tls_key_path: Option<String>,

    /// S3
    s3_access_key: String,
    s3_secret_key: String,
    s3_endpoint_url: Option<String>,
    s3_use_path_style: bool,
    s3_region: Option<String>,
    s3_bucket_name: String,
}

pub struct Config {
    /// Database
    pub database_url: String,

    /// Collabora
    pub collabora_url: String,

    /// Backend
    pub port: u16,
    pub backend_url: Arc<String>,
    pub frontend_url: Arc<String>,
    pub tls_config: Option<RustlsConfig>,

    /// S3
    pub s3_access_key: String,
    pub s3_secret_key: String,
    pub s3_endpoint_url: Option<String>,
    pub s3_use_path_style: bool,
    pub s3_region: Region,
    pub s3_bucket_name: String,
}

impl Config {
    pub async fn load() -> Self {
        let env = envy::from_env::<Env>().expect("Failed to load environment variables");

        let url = format!(
            "{}://{}{}",
            match env.https {
                true => "https",
                false => "http",
            },
            env.backend_host,
            match env.backend_port {
                None => "".into(),
                Some(port) => match port {
                    80 | 443 => "".into(),
                    _ => format!(":{port}"),
                },
            },
        );

        Self {
            // Database
            database_url: env.database_url,

            // Backend
            port: env.backend_port.unwrap_or(8000),
            frontend_url: Arc::new(env.frontend_url),
            backend_url: Arc::new(url),
            tls_config: {
                match (env.https, env.tls_cert_path, env.tls_key_path) {
                    (true, Some(cert_path), Some(key_path)) => {
                        RustlsConfig::from_pem_file(cert_path, key_path).await.ok()
                    }
                    _ => None,
                }
            },

            // Collabora
            collabora_url: env.collabora_url,

            s3_access_key: env.s3_access_key,
            s3_secret_key: env.s3_secret_key,
            s3_endpoint_url: env.s3_endpoint_url,
            s3_use_path_style: env.s3_use_path_style,
            s3_region: Region::new(env.s3_region.unwrap_or("ap-southeast-1".into())),
            s3_bucket_name: env.s3_bucket_name,
        }
    }
}
