pub mod database;
pub mod http;
// Preserve the existing public database-model path.
pub use database::types as models;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

commitment_issues::include_metadata!();

pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .expect("failed to initialize tracing");
}

pub fn print_metadata() {
    info!("Here is the binary metadata");
    info!(schema_version = %metadata::schema(), "metadata");
    info!(compile_time = %metadata::compile_time(), "metadata");
    info!(commit_hash = %metadata::short_hash(), "metadata");
    info!(is_dirty_build = %metadata::is_dirty(), "metadata");
    info!(tag_description = %metadata::tag_describe(), "metadata");
    info!(last_author = %metadata::last_author(), "metadata");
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
