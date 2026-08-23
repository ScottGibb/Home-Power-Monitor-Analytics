use home_power_monitor_analytics::{
    database::{self, initialise_database},
    http,
    http::run_http_endpoint,
    init_tracing, load_env, print_metadata,
};
use tracing::{info, warn};

#[tokio::main]
async fn main() {
    load_env();
    init_tracing();
    print_metadata();
    info!("Loading environment variables from .env file");
    let pool = initialise_database(database::get_database_config())
        .await
        .expect("This should not fail");
    match run_http_endpoint(pool, http::get_http_config()).await {
        Ok(_) => info!("HTTP Endpoint Online"),
        Err(err) => warn!("HTTP Endpoint failed {}", err),
    }
    tokio::signal::ctrl_c().await.expect("This should not fail");
}
