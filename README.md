# envconfig

[![Crates.io](https://img.shields.io/crates/v/envconfig.svg)](https://crates.io/crates/envconfig)
[![Documentation](https://docs.rs/envconfig/badge.svg)](https://docs.rs/envconfig)
[![License](https://img.shields.io/crates/l/envconfig.svg)](LICENSE)

A modern, type-safe environment configuration library for Rust with derive macros, beautiful error messages, and first-class `.env` file support.

## Features

- **Type-safe derive macro** - Define your config once, get parsing and validation for free
- **Beautiful error messages** - Clear, actionable errors with suggestions and fix instructions
- **Secret handling** - Built-in `Secret<T>` type that masks values in logs and debug output
- **Multi-file .env support** - Automatic loading of `.env`, `.env.local`, `.env.{environment}` files
- **Variable substitution** - Use `${VAR}` syntax in `.env` files
- **Nested configurations** - Compose configs with automatic prefix support
- **Duration parsing** - Human-readable durations like `30s`, `5m`, `1h`
- **Auto-documentation** - Generate Markdown docs from your config struct

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
envconfig = "0.1"
```

## Quick Start

```rust
use envconfig::{EnvConfig, FromEnv};

#[derive(EnvConfig, Debug)]
struct Config {
    /// Database connection URL
    #[envconfig(name = "DATABASE_URL")]
    database_url: String,

    /// Server port to bind to
    #[envconfig(name = "PORT", default = "8080")]
    port: u16,

    /// Enable debug mode
    #[envconfig(name = "DEBUG", default = "false")]
    debug: bool,
}

fn main() -> Result<(), envconfig::Error> {
    // Automatically loads from .env files and environment
    let config = Config::init()?;
    
    println!("Connecting to {} on port {}", config.database_url, config.port);
    Ok(())
}
```

## Derive Macro Attributes

| Attribute | Description | Example |
|-----------|-------------|---------|
| `name` | Environment variable name | `#[envconfig(name = "MY_VAR")]` |
| `default` | Default value if not set | `#[envconfig(default = "8080")]` |
| `optional` | Make field optional (wraps in `Option<T>`) | `#[envconfig(optional)]` |
| `secret` | Mark as sensitive (masks in Debug output) | `#[envconfig(secret)]` |
| `nested` | Nest another EnvConfig struct | `#[envconfig(nested)]` |
| `prefix` | Add prefix to nested config variable names | `#[envconfig(nested, prefix = "DB_")]` |
| `skip` | Skip field (must have Default impl) | `#[envconfig(skip)]` |

## Secret Handling

Protect sensitive values from accidental logging:

```rust
use envconfig::{EnvConfig, FromEnv, Secret};

#[derive(EnvConfig, Debug)]
struct Config {
    #[envconfig(name = "API_KEY", secret)]
    api_key: Secret<String>,
}

let config = Config::init()?;

// Prints: Config { api_key: Secret(****) }
println!("{:?}", config);

// Access the actual value when needed
let key: &String = config.api_key.expose();
```

## Nested Configurations

Organize complex configurations with nested structs:

```rust
use envconfig::{EnvConfig, FromEnv};

#[derive(EnvConfig, Debug)]
struct DatabaseConfig {
    #[envconfig(name = "HOST", default = "localhost")]
    host: String,
    
    #[envconfig(name = "PORT", default = "5432")]
    port: u16,
}

#[derive(EnvConfig, Debug)]
struct Config {
    #[envconfig(nested, prefix = "DB_")]
    database: DatabaseConfig,
    
    #[envconfig(nested, prefix = "REDIS_")]
    cache: DatabaseConfig,
}

// This will read:
// - DB_HOST, DB_PORT for database
// - REDIS_HOST, REDIS_PORT for cache
let config = Config::init()?;
```

## .env File Loading

envconfig automatically loads `.env` files in a specific order:

1. `.env` - Base configuration
2. `.env.local` - Local overrides (gitignored)
3. `.env.{environment}` - Environment-specific (e.g., `.env.production`)
4. `.env.{environment}.local` - Environment-specific local overrides
5. System environment variables (highest priority)

### Variable Substitution

Use variables from other entries or the system environment:

```env
BASE_URL=https://api.example.com
API_ENDPOINT=${BASE_URL}/v1
HOME_CONFIG=${HOME}/.config/myapp
```

## Type Support

envconfig supports parsing many types out of the box:

| Type | Example Value |
|------|---------------|
| `String` | `hello world` |
| `bool` | `true`, `false`, `1`, `0`, `yes`, `no`, `on`, `off` |
| `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | `42` |
| `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | `-42` |
| `f32`, `f64` | `3.14` |
| `char` | `a` |
| `PathBuf` | `/path/to/file` |
| `IpAddr`, `Ipv4Addr`, `Ipv6Addr` | `127.0.0.1` |
| `SocketAddr` | `127.0.0.1:8080` |
| `Duration` | `30s`, `5m`, `2h`, `100ms` |
| `Vec<T>` | `a,b,c` (comma-separated) |
| `Option<T>` | Any value or empty |

## Error Messages

envconfig provides beautiful, actionable error messages:

```
┌─ Configuration Error ─────────────────────────────────────────┐
│                                                                │
│  [ERR] Missing required field                                  │
│                                                                │
│  Field: DATABASE_URL                                           │
│  Type:  String                                                 │
│                                                                │
│  This environment variable is required but was not found       │
│  in either .env files or system environment.                   │
│                                                                │
│  To fix: Set the DATABASE_URL environment variable:            │
│    export DATABASE_URL="your-value-here"                       │
│  Or add it to your .env file:                                  │
│    DATABASE_URL=your-value-here                                │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

## Documentation Generation

Generate Markdown documentation from your config struct:

```rust
use envconfig::{EnvConfig, FromEnv};

#[derive(EnvConfig)]
struct Config {
    /// The database connection URL
    #[envconfig(name = "DATABASE_URL")]
    database_url: String,

    /// Port to listen on
    #[envconfig(name = "PORT", default = "8080")]
    port: u16,
}

fn main() {
    // Print help to terminal
    envconfig::print_config_help::<Config>();
    
    // Or generate Markdown
    let docs = envconfig::generate_config_docs::<Config>();
    println!("{}", docs);
}
```

Output:

```markdown
## Environment Variables

| Variable | Type | Required | Default | Description |
|----------|------|----------|---------|-------------|
| `DATABASE_URL` | String | Yes | - | The database connection URL |
| `PORT` | u16 | No | `8080` | Port to listen on |
```

## Advanced Usage

### Custom Environment Source (Testing)

Use `init_from_hashmap` to avoid environment variable race conditions in tests:

```rust
use envconfig::{EnvConfig, FromEnv};
use std::collections::HashMap;

#[derive(EnvConfig, Debug)]
struct Config {
    #[envconfig(name = "HOST")]
    host: String,
}

// Use a custom environment map (great for testing)
let mut env = HashMap::new();
env.insert("HOST".to_string(), "custom.example.com".to_string());

let config = Config::init_from_hashmap(&env)?;
```

### Custom Types

Use the `impl_value_parser_from_str!` macro to add support for your own types:

```rust
use envconfig::{EnvConfig, impl_value_parser_from_str};

enum LogLevel { Debug, Info, Warn, Error }

impl std::str::FromStr for LogLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "debug" => Ok(LogLevel::Debug),
            "info" => Ok(LogLevel::Info),
            "warn" => Ok(LogLevel::Warn),
            "error" => Ok(LogLevel::Error),
            _ => Err(format!("Unknown log level: {}", s)),
        }
    }
}

impl_value_parser_from_str!(LogLevel, "LogLevel");
```

### Load from Specific Directory

```rust
use envconfig::{EnvConfig, FromEnv};

#[derive(EnvConfig, Debug)]
struct Config {
    #[envconfig(name = "APP_NAME")]
    app_name: String,
}

// Loads .env files from the specified directory
let config = Config::init_from_path("./config")?;
```

## Comparison with Other Libraries

| Feature | envconfig | dotenvy | config | envy |
|---------|-----------|---------|--------|------|
| Derive macro | Yes | No | No | Yes |
| .env file loading | Yes | Yes | No | No |
| Beautiful errors | Yes | No | No | No |
| Secret masking | Yes | No | No | No |
| Duration parsing | Yes | No | No | No |
| Variable substitution | Yes | No | Yes | No |
| Auto-documentation | Yes | No | No | No |
| Nested configs | Yes | N/A | Yes | Yes |
| HashMap testing | Yes | N/A | N/A | Yes |
| Maintained | Yes | Yes | Yes | Limited |

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
