use home_power_monitor_analytics::{
    database::{self, initialise_database},
    http,
    http::run_http_endpoint,
    init_tracing, load_env,
    models::Device,
    print_metadata,
};
use tracing::{info, warn};

#[tokio::main]
async fn main() {
    print_metadata();
    init_tracing();
    info!("Loading environment variables from .env file");
    load_env();
    let pool = initialise_database(database::get_database_config())
        .await
        .expect("This should not fail");
    match run_http_endpoint(pool, http::get_http_config()).await {
        Ok(_) => info!("HTTP Endpoint Online"),
        Err(err) => warn!("HTTP Endpoint failed {}", err),
    }
    tokio::signal::ctrl_c().await.expect("This should not fail");
}
