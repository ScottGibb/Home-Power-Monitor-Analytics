use home_power_monitor_analytics::{
    http::{self, types::*},
    load_env,
};
use reqwest::Client;
use serde::Deserialize;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let client = Client::new();
    let config = http::get_http_config();

    let url = format!("http://{}:{}/devices", config.bind_address, config.port);
    let resp = client.get(&url).send().await?;

    let json = resp.json::<VersionResponse>().await?;

    println!("Server returned: {:#?}", version);
    Ok(())
}
