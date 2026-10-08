#[derive(serde::Deserialize)]
pub struct Config {
    #[serde(rename = "database_ip_address")]
    pub ip_address: String,
    #[serde(rename = "database_port")]
    pub port: u16,
    #[serde(rename = "database_name")]
    pub database_name: String,
    #[serde(rename = "database_username")]
    pub username: String,
    #[serde(rename = "database_password")]
    pub password: String,
}
