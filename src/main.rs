mod global;
mod modules;

use dotenvy::dotenv;
use tracing::error;
use tracing_subscriber::fmt::time::SystemTime;

use crate::global::start_server;

#[tokio::main]
async fn main() {
    dotenv().ok();

    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install ring provider");

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=info", env!("CARGO_CRATE_NAME")).into()),
        )
        .with_timer(SystemTime)
        .with_file(true)
        .with_line_number(true)
        .init();

    // Logs to console on panics
    std::panic::set_hook(Box::new(|error| error!("\n\nPANIC: {error:#?}\n")));

    start_server().await;
}
