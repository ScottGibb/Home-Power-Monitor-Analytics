pub mod database;
pub mod http;
pub mod models;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

commitment_issues::include_metadata!();

pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

pub fn print_metadata() {
    println!("\n Here is the binary's metadata:\n");
    println!("Schema version:  {}", metadata::schema());
    println!("Compile time:    {}", metadata::compile_time());
    println!("Commit hash:     {}", metadata::short_hash());
    println!("Is dirty build:  {}", metadata::is_dirty());
    println!("Tag description: {}", metadata::tag_describe());
    println!("Last author:     {}", metadata::last_author());
}

pub fn load_env() {
    match dotenvy::dotenv() {
        Ok(path) => {
            info!("Successfully loaded environment from: {:?}", path);
        }
        Err(dotenvy::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            warn!(
                "No .env file found at project root. Falling back to system environment variables."
            );
        }
        Err(e) => {
            warn!("Failed to read .env file: {:?}", e);
        }
    }
}
