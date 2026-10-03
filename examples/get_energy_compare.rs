use home_power_monitor_analytics::{
    http::{self, types::EnergyCompareResponse},
    load_env,
};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    let client = Client::new();
    let config = http::get_http_config();
    let device_id = 1;
    let url = format!(
        "http://{}:{}/devices/{}/energy/compare?start_time=2026-08-23T15:09:00Z&end_time=2026-08-23T15:11:00Z&comparison=previous_period",
        config.bind_address, config.port, device_id,
    );

    let response = client.get(url).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let message = response.text().await?;
        return Err(format!("API request failed ({status}): {message}").into());
    }

    let energy: EnergyCompareResponse = response.json().await?;

    println!("{}", serde_json::to_string_pretty(&energy)?);

    Ok(())
}
