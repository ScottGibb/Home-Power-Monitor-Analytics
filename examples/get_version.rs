use home_power_monitor_analytics::{http::types::*, load_env};
use reqwest::Client;
use serde::Deserialize;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();

    let resp = client
        .get("http://" + config.http_bind_address + ":" + config.port_num + "/version")
        .send()
        .await?;

    let json = resp.json::<VersionResponse>().await?;

    println!("Server returned: {:#?}", version);
    Ok(())
}
