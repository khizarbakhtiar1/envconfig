//! Example demonstrating validation and error messages.
//!
//! Run with: cargo run --example validation

use envconfig::{EnvConfig, FromEnv};
use std::net::SocketAddr;
use std::time::Duration;

/// Configuration with various types that need validation
#[derive(EnvConfig, Debug)]
struct ValidatedConfig {
    /// Socket address to bind to (e.g., "127.0.0.1:8080")
    #[envconfig(name = "BIND_ADDR")]
    bind_address: SocketAddr,

    /// Request timeout (e.g., "30s", "5m", "100ms")
    #[envconfig(name = "TIMEOUT", default = "30s")]
    timeout: Duration,

    /// List of allowed origins (comma-separated)
    #[envconfig(name = "CORS_ORIGINS", default = "*")]
    allowed_origins: Vec<String>,

    /// Maximum request body size in bytes
    #[envconfig(name = "MAX_BODY_SIZE", default = "1048576")]
    max_body_size: usize,

    /// Number of worker threads (must be positive)
    #[envconfig(name = "WORKERS", default = "4")]
    workers: u16,
}

fn demo_successful_config() -> Result<(), envconfig::Error> {
    println!("=== Demo: Successful Configuration ===\n");

    // Set valid environment variables
    std::env::set_var("BIND_ADDR", "127.0.0.1:8080");
    std::env::set_var("TIMEOUT", "60s");
    std::env::set_var("CORS_ORIGINS", "http://localhost:3000,https://example.com");
    std::env::set_var("MAX_BODY_SIZE", "5242880");
    std::env::set_var("WORKERS", "8");

    let config = ValidatedConfig::init()?;

    println!("Configuration loaded successfully:");
    println!("  Bind Address: {}", config.bind_address);
    println!("  Timeout: {:?}", config.timeout);
    println!("  Allowed Origins: {:?}", config.allowed_origins);
    println!("  Max Body Size: {} bytes", config.max_body_size);
    println!("  Workers: {}", config.workers);
    println!();

    Ok(())
}

fn demo_missing_field_error() {
    println!("=== Demo: Missing Field Error ===\n");

    // Remove the required variable
    std::env::remove_var("BIND_ADDR");

    match ValidatedConfig::init() {
        Ok(_) => println!("Unexpected success!"),
        Err(e) => {
            println!("Error occurred (as expected):\n");
            println!("{}", e);
        }
    }
}

fn demo_parse_error() {
    println!("=== Demo: Parse Error ===\n");

    // Set an invalid value
    std::env::set_var("BIND_ADDR", "not-a-valid-address");

    match ValidatedConfig::init() {
        Ok(_) => println!("Unexpected success!"),
        Err(e) => {
            println!("Error occurred (as expected):\n");
            println!("{}", e);
        }
    }
}

fn demo_integer_parse_error() {
    println!("=== Demo: Integer Parse Error ===\n");

    // Set required field
    std::env::set_var("BIND_ADDR", "127.0.0.1:8080");
    // Set an invalid integer
    std::env::set_var("WORKERS", "not-a-number");

    match ValidatedConfig::init() {
        Ok(_) => println!("Unexpected success!"),
        Err(e) => {
            println!("Error occurred (as expected):\n");
            println!("{}", e);
        }
    }
}

fn main() {
    // Demo successful configuration
    if let Err(e) = demo_successful_config() {
        eprintln!("Unexpected error: {}", e);
    }

    // Reset for next demo
    std::env::remove_var("BIND_ADDR");
    std::env::remove_var("TIMEOUT");
    std::env::remove_var("CORS_ORIGINS");
    std::env::remove_var("MAX_BODY_SIZE");
    std::env::remove_var("WORKERS");

    // Demo missing field error
    demo_missing_field_error();

    println!("\n{}\n", "=".repeat(60));

    // Demo parse error
    demo_parse_error();

    println!("\n{}\n", "=".repeat(60));

    // Demo integer parse error
    demo_integer_parse_error();

    println!("\n=== Documentation Generation ===\n");
    println!("{}", envconfig::generate_config_docs::<ValidatedConfig>());
}
