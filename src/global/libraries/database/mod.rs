use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::time::sleep;
use tracing::error;

pub async fn connect_db(connection_string: &str) -> PgPool {
    loop {
        match PgPoolOptions::new()
            .max_connections(50)
            .connect(connection_string)
            .await
        {
            Ok(pool) => break pool,
            Err(err) => {
                error!("Cannot connect to the database, retrying: {err:#?}");
                sleep(Duration::from_secs(5)).await
            }
        }
    }
}
