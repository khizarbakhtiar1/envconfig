//! Basic usage example for envconfig.
//!
//! Run with: cargo run --example basic
//!
//! Make sure to create a .env file in the project root with:
//! ```
//! DATABASE_URL=postgres://localhost/mydb
//! PORT=3000
//! DEBUG=true
//! ```

use envconfig::{EnvConfig, FromEnv};

/// Application configuration loaded from environment variables.
#[derive(EnvConfig, Debug)]
struct Config {
    /// The database connection URL
    #[envconfig(name = "DATABASE_URL")]
    database_url: String,

    /// The port to listen on (defaults to 8080)
    #[envconfig(default = "8080")]
    port: u16,

    /// Whether debug mode is enabled
    #[envconfig(default = "false")]
    debug: bool,

    /// Optional log level
    #[envconfig(optional)]
    log_level: Option<String>,
}

fn main() -> Result<(), envconfig::Error> {
    // For demo purposes, set some env vars
    std::env::set_var("DATABASE_URL", "postgres://localhost/demo");
    std::env::set_var("PORT", "3000");
    std::env::set_var("DEBUG", "true");

    // Load configuration from environment
    let config = Config::init()?;

    println!("Configuration loaded successfully!\n");
    println!("Database URL: {}", config.database_url);
    println!("Port: {}", config.port);
    println!("Debug: {}", config.debug);
    println!("Log Level: {:?}", config.log_level);

    // Print configuration help
    println!("\n--- Configuration Documentation ---");
    envconfig::print_config_help::<Config>();

    Ok(())
}
