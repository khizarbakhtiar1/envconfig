//! # Envconfig
//!
//! A modern, type-safe environment configuration library for Rust with derive macros,
//! validation, and excellent error messages.
//!
//! ## Features
//!
//! - **Type-safe**: Derive macro for compile-time checked configuration structs
//! - **Validation**: Built-in validators with custom validation support
//! - **Secret masking**: Sensitive fields are masked in Debug output
//! - **Multi-environment**: Support for .env, .env.local, .env.production, etc.
//! - **Nested configs**: Support for nested configuration structures
//! - **Excellent errors**: Clear, actionable error messages with suggestions
//! - **Documentation**: Auto-generated documentation for your configuration
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use envconfig::EnvConfig;
//!
//! #[derive(EnvConfig, Debug)]
//! struct Config {
//!     /// The database connection URL
//!     #[envconfig(name = "DATABASE_URL")]
//!     database_url: String,
//!
//!     /// Server port (defaults to 8080)
//!     #[envconfig(default = "8080")]
//!     port: u16,
//!
//!     /// API secret key (masked in logs)
//!     #[envconfig(secret)]
//!     api_key: String,
//!
//!     /// Optional feature flag
//!     #[envconfig(optional)]
//!     feature_flag: Option<bool>,
//! }
//!
//! fn main() -> Result<(), envconfig::Error> {
//!     // Load from .env file and environment
//!     let config = Config::init()?;
//!     println!("Server starting on port {}", config.port);
//!     Ok(())
//! }
//! ```
//!
//! ## Loading .env Files
//!
//! Envconfig automatically loads environment variables from files in this order:
//!
//! 1. `.env` - Base configuration
//! 2. `.env.local` - Local overrides (not committed to VCS)
//! 3. `.env.{environment}` - Environment-specific (e.g., `.env.production`)
//! 4. `.env.{environment}.local` - Environment-specific local overrides
//! 5. Actual environment variables (highest priority)
//!
//! ```rust,ignore
//! // Load with default settings
//! let config = Config::init()?;
//!
//! // Load with specific environment
//! let config = Config::init_with_env("production")?;
//!
//! // Load from a specific directory
//! let config = Config::init_from_path("./config")?;
//! ```

mod error;
mod loader;
mod parser;
mod value;

pub use envconfig_derive::EnvConfig;
pub use error::{Error, ErrorKind, FieldError};
pub use loader::{EnvLoader, LoadOptions};
pub use parser::ValueParser;
pub use value::{EnvValue, Secret};

/// Trait for types that can be loaded from environment configuration.
///
/// This trait is automatically implemented by the `#[derive(EnvConfig)]` macro.
///
/// # Example
///
/// ```rust,ignore
/// use envconfig::{EnvConfig, FromEnv};
///
/// #[derive(EnvConfig)]
/// struct DatabaseConfig {
///     #[envconfig(name = "DB_HOST", default = "localhost")]
///     host: String,
///     
///     #[envconfig(name = "DB_PORT", default = "5432")]
///     port: u16,
/// }
///
/// let config = DatabaseConfig::init()?;
/// ```
pub trait FromEnv: Sized {
    /// Initialize configuration from environment variables.
    ///
    /// This loads from `.env` files and the system environment,
    /// with environment variables taking precedence.
    fn init() -> Result<Self, Error>;

    /// Initialize configuration with a specific environment name.
    ///
    /// This will load `.env.{env}` in addition to the base `.env` file.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let config = Config::init_with_env("production")?;
    /// // Loads: .env, .env.local, .env.production, .env.production.local
    /// ```
    fn init_with_env(env: &str) -> Result<Self, Error>;

    /// Initialize configuration from a specific directory path.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let config = Config::init_from_path("./config")?;
    /// ```
    fn init_from_path(path: impl AsRef<std::path::Path>) -> Result<Self, Error>;

    /// Initialize configuration with custom options.
    fn init_with_options(options: LoadOptions) -> Result<Self, Error>;

    /// Initialize configuration from a HashMap.
    ///
    /// This is primarily useful for testing, as it avoids environment variable
    /// race conditions when tests run in parallel.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use std::collections::HashMap;
    ///
    /// let mut env = HashMap::new();
    /// env.insert("DATABASE_URL".to_string(), "postgres://localhost/test".to_string());
    /// env.insert("PORT".to_string(), "3000".to_string());
    ///
    /// let config = Config::init_from_hashmap(&env)?;
    /// ```
    fn init_from_hashmap(map: &std::collections::HashMap<String, String>) -> Result<Self, Error>;

    /// Initialize configuration from an existing loader.
    ///
    /// This is used internally for nested configuration structs to share
    /// the same environment source as the parent config.
    fn init_from_loader(loader: &EnvLoader) -> Result<Self, Error>;

    /// Get the configuration field descriptors for documentation.
    fn describe() -> Vec<FieldDescriptor>;
}

/// Describes a configuration field for documentation purposes.
#[derive(Debug, Clone)]
pub struct FieldDescriptor {
    /// The environment variable name
    pub env_name: String,
    /// The Rust field name
    pub field_name: String,
    /// The type of the field
    pub type_name: String,
    /// Documentation comment from the field
    pub description: Option<String>,
    /// Default value if any
    pub default: Option<String>,
    /// Whether the field is optional
    pub optional: bool,
    /// Whether the field is a secret
    pub secret: bool,
}

impl FieldDescriptor {
    /// Create a new field descriptor.
    pub fn new(env_name: impl Into<String>, field_name: impl Into<String>, type_name: impl Into<String>) -> Self {
        Self {
            env_name: env_name.into(),
            field_name: field_name.into(),
            type_name: type_name.into(),
            description: None,
            default: None,
            optional: false,
            secret: false,
        }
    }

    /// Set the description.
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Set the default value.
    pub fn with_default(mut self, default: impl Into<String>) -> Self {
        self.default = Some(default.into());
        self
    }

    /// Mark as optional.
    pub fn as_optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// Mark as secret.
    pub fn as_secret(mut self) -> Self {
        self.secret = true;
        self
    }
}

/// Print a formatted table of configuration fields.
///
/// This is useful for generating documentation or help output.
///
/// # Example
///
/// ```rust,ignore
/// envconfig::print_config_help::<Config>();
/// ```
pub fn print_config_help<T: FromEnv>() {
    let descriptors = T::describe();
    
    println!("\n{}", "═".repeat(80));
    println!("  ENVIRONMENT CONFIGURATION");
    println!("{}\n", "═".repeat(80));
    
    for desc in descriptors {
        let required = if desc.optional { "optional" } else { "required" };
        let secret = if desc.secret { " [secret]" } else { "" };
        
        println!("  {}{}", desc.env_name, secret);
        println!("  ├─ Type: {}", desc.type_name);
        println!("  ├─ Status: {}", required);
        
        if let Some(default) = &desc.default {
            println!("  ├─ Default: {}", default);
        }
        
        if let Some(description) = &desc.description {
            println!("  └─ {}", description);
        } else {
            println!("  └─ (no description)");
        }
        
        println!();
    }
    
    println!("{}", "═".repeat(80));
}

/// Generate markdown documentation for configuration.
pub fn generate_config_docs<T: FromEnv>() -> String {
    let descriptors = T::describe();
    let mut output = String::new();
    
    output.push_str("# Environment Configuration\n\n");
    output.push_str("| Variable | Type | Required | Default | Description |\n");
    output.push_str("|----------|------|----------|---------|-------------|\n");
    
    for desc in descriptors {
        let required = if desc.optional { "No" } else { "Yes" };
        let default = desc.default.as_deref().unwrap_or("-");
        let description = desc.description.as_deref().unwrap_or("-");
        let secret_marker = if desc.secret { " [secret]" } else { "" };
        
        output.push_str(&format!(
            "| `{}`{} | {} | {} | {} | {} |\n",
            desc.env_name, secret_marker, desc.type_name, required, default, description
        ));
    }
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_descriptor() {
        let desc = FieldDescriptor::new("DATABASE_URL", "database_url", "String")
            .with_description("The database connection string")
            .with_default("postgres://localhost/db")
            .as_secret();

        assert_eq!(desc.env_name, "DATABASE_URL");
        assert_eq!(desc.field_name, "database_url");
        assert!(desc.secret);
        assert!(desc.default.is_some());
    }
}
