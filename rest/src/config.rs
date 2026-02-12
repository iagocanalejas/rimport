use std::env;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub struct Config {
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let host = env::var("DATABASE_HOST").expect("DATABASE_HOST not set");
        let name = env::var("DATABASE_NAME").expect("DATABASE_NAME not set");
        let user = env::var("DATABASE_USERNAME").expect("DATABASE_USERNAME not set");
        let pass = env::var("DATABASE_PASSWORD").expect("DATABASE_PASSWORD not set");

        let database_url = format!("postgres://{}:{}@{}/{}", user, pass, host, name);

        Self { database_url }
    }
}

pub fn setup_logging() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting server on port 3000...");
}
