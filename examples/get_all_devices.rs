use home_power_monitor_analytics::http::types::*;
use reqwest::Client;
use serde::Deserialize;

async fn get_version() -> Result<VersionResponse, reqwest::Error> {
    // 1️⃣ Create a client (you can reuse it across calls)
    let client = Client::new();
    let config = http::get_http_config();
    // 2️⃣ Send the request
    let resp = client
        .get("http://" + config.http_bind_address + ":" + config.port_num + "/version")
        .send()
        .await?;

    // 3️⃣ Parse JSON into our struct
    let json = resp.json::<VersionResponse>().await?;

    Ok(json)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let version = get_version().await?;
    println!("Server returned: {:#?}", version);
    Ok(())
}
