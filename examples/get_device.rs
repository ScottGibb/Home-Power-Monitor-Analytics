use home_power_monitor_analytics::{http, load_env, models::Device};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();
    let device_id = 1;

    let url = format!(
        "http://{}:{}/devices/{}",
        config.bind_address, config.port, device_id
    );
    let response = client.get(&url).send().await?.error_for_status()?;
    let device: Device = response.json().await?;

    println!("{}", serde_json::to_string_pretty(&device)?);

    Ok(())
}
