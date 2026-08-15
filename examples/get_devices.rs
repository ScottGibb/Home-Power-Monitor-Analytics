use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    let config = http::get_http_config();

    let resp = client
        .get("http://" + config.http_bind_address + ":" + config.port_num + "/devices")
        .send()
        .await?;

    // Deserialize JSON into Vec<Device>
    let devices: Vec<Device> = resp.json().await?;
    println!("Got {} device(s):", devices.len());

    for d in &devices {
        println!("{:?}", d);
    }

    Ok(())
}
