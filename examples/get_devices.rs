use home_power_monitor_analytics::{database::types::Device, http, load_env};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();

    let config = http::get_http_config();

    let url = format!("http://{}:{}/devices", config.bind_address, config.port);
    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let message = response.text().await?;
        return Err(format!("API request failed ({status}): {message}").into());
    }

    // Deserialize JSON into Vec<Device>
    let devices: Vec<Device> = response.json().await?;
    println!("Got {} device(s):", devices.len());

    for d in &devices {
        println!("{:?}", d);
    }

    Ok(())
}
