use envy;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::error::Error;
use tracing::info;

#[must_use]
pub fn get_database_config() -> Config {
    envy::from_env::<Config>().expect("Failed to parse database config from environment")
}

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

pub type DataBaseClient = PgPool;

pub async fn initialise_database(config: Config) -> Result<DataBaseClient, Box<dyn Error>> {
    let connect_options = PgConnectOptions::new()
        .host(&config.ip_address)
        .port(config.port)
        .database(&config.database_name)
        .username(&config.username)
        .password(&config.password);

    // Create a connection pool (defaults to max 10 connections)
    let pool = PgPoolOptions::new().connect_with(connect_options).await?;
    info!(
        "Successfully connected to Database {:?}",
        config.database_name
    );
    Ok(pool)
}
