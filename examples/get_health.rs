use home_power_monitor_analytics::{http, load_env};
use reqwest::{self, Client};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();

    let url = format!("http://{}:{}/health", config.bind_address, config.port);
    let response = client.get(&url).send().await?;

    if response.status().is_success() {
        println!("API is healthy!");
    } else {
        eprintln!("API health check failed: {}", response.status());
    }

    Ok(())
}
