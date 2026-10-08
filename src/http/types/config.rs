use std::num::NonZeroU32;

#[derive(serde::Deserialize)]
pub struct HttpConfig {
    #[serde(rename = "http_bind_address")]
    pub bind_address: std::net::IpAddr,
    #[serde(rename = "http_port")]
    pub port: u16,
    #[serde(rename = "http_max_series_buckets")]
    pub max_series_buckets: NonZeroU32,
    /// Base URL of the live Home Power Monitor service.
    #[serde(default, rename = "monitor_base_url")]
    pub monitor_base_url: Option<String>,
}
