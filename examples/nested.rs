//! Example of nested configuration structures.
//!
//! Run with: cargo run --example nested

use envconfig::{EnvConfig, FromEnv, Secret};

/// Database configuration
#[derive(EnvConfig, Debug)]
#[envconfig(prefix = "DB_")]
struct DatabaseConfig {
    /// Database host
    #[envconfig(default = "localhost")]
    host: String,

    /// Database port
    #[envconfig(default = "5432")]
    port: u16,

    /// Database name
    #[envconfig(name = "NAME", default = "app")]
    database: String,

    /// Database user
    #[envconfig(default = "postgres")]
    user: String,

    /// Database password (secret, won't show in logs)
    #[envconfig(secret, default = "")]
    password: Secret<String>,
}

/// Redis cache configuration  
#[derive(EnvConfig, Debug)]
#[envconfig(prefix = "REDIS_")]
struct RedisConfig {
    /// Redis host
    #[envconfig(default = "localhost")]
    host: String,

    /// Redis port
    #[envconfig(default = "6379")]
    port: u16,

    /// Redis database number
    #[envconfig(default = "0")]
    db: u8,
}

/// HTTP server configuration
#[derive(EnvConfig, Debug)]
#[envconfig(prefix = "SERVER_")]
struct ServerConfig {
    /// Server host to bind to
    #[envconfig(default = "0.0.0.0")]
    host: String,

    /// Server port
    #[envconfig(default = "8080")]
    port: u16,

    /// Request timeout in seconds
    #[envconfig(default = "30")]
    timeout_secs: u64,

    /// Maximum number of connections
    #[envconfig(default = "1000")]
    max_connections: usize,
}

/// Main application configuration
#[derive(Debug)]
struct AppConfig {
    database: DatabaseConfig,
    redis: RedisConfig,
    server: ServerConfig,
    app_name: String,
    environment: String,
}

impl AppConfig {
    fn load() -> Result<Self, envconfig::Error> {
        Ok(Self {
            database: DatabaseConfig::init()?,
            redis: RedisConfig::init()?,
            server: ServerConfig::init()?,
            app_name: std::env::var("APP_NAME").unwrap_or_else(|_| "my-app".to_string()),
            environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        })
    }
}

fn main() -> Result<(), envconfig::Error> {
    // Set some example environment variables
    std::env::set_var("DB_HOST", "db.example.com");
    std::env::set_var("DB_PASSWORD", "super-secret-password");
    std::env::set_var("REDIS_HOST", "redis.example.com");
    std::env::set_var("SERVER_PORT", "3000");
    std::env::set_var("APP_NAME", "awesome-app");
    std::env::set_var("ENVIRONMENT", "production");

    let config = AppConfig::load()?;

    println!("Application Configuration");
    println!("=========================\n");
    
    println!("App: {} ({})", config.app_name, config.environment);
    println!();
    
    println!("Database:");
    println!("  Host: {}", config.database.host);
    println!("  Port: {}", config.database.port);
    println!("  Database: {}", config.database.database);
    println!("  User: {}", config.database.user);
    println!("  Password: {:?}", config.database.password); // Will show "Secret(****)"
    println!();
    
    println!("Redis:");
    println!("  Host: {}", config.redis.host);
    println!("  Port: {}", config.redis.port);
    println!("  DB: {}", config.redis.db);
    println!();
    
    println!("Server:");
    println!("  Host: {}", config.server.host);
    println!("  Port: {}", config.server.port);
    println!("  Timeout: {}s", config.server.timeout_secs);
    println!("  Max Connections: {}", config.server.max_connections);

    println!("\n--- Database Config Documentation ---");
    envconfig::print_config_help::<DatabaseConfig>();

    Ok(())
}
