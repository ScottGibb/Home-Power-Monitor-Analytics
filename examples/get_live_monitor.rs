use home_power_monitor_analytics::{http, load_env};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    load_env();
    let config = http::get_http_config();
    let client = reqwest::Client::new();
    for path in [
        "power/instant",
        "power/average",
        "energy/today",
        "energy/lifetime",
        "cost/today",
        "display",
        "version",
    ] {
        let url = format!(
            "http://{}:{}/api/v1/{path}",
            config.bind_address, config.port
        );
        let response = client.get(url).send().await?;
        let status = response.status();
        println!("{path} ({status}): {}", response.text().await?);
    }
    Ok(())
}
