use home_power_monitor_analytics::{http, load_env, models::Device};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();

    let config = http::get_http_config();

    let url = format!("http://{}:{}/devices", config.bind_address, config.port);
    let resp = client.get(&url).send().await?;

    // Deserialize JSON into Vec<Device>
    let devices: Vec<Device> = resp.json().await?;
    println!("Got {} device(s):", devices.len());

    for d in &devices {
        println!("{:?}", d);
    }

    Ok(())
}
