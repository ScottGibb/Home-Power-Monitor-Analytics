use home_power_monitor_analytics::{http, load_env};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();

    let url = format!("http://{}:{}/version", config.bind_address, config.port);
    let resp = client.get(&url).send().await?;

    let version = resp.json::<serde_json::Value>().await?;

    println!(
        "Server returned:\n{}",
        serde_json::to_string_pretty(&version)?
    );
    Ok(())
}
