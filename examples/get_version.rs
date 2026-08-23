use home_power_monitor_analytics::{http, load_env};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();

    let url = format!("http://{}:{}/version", config.bind_address, config.port);
    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let message = response.text().await?;
        return Err(format!("API request failed ({status}): {message}").into());
    }

    let version = response.json::<serde_json::Value>().await?;

    println!(
        "Server returned:\n{}",
        serde_json::to_string_pretty(&version)?
    );
    Ok(())
}
