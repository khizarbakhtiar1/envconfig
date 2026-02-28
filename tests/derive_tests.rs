//! Integration tests for the EnvConfig derive macro.
//!
//! These tests verify the end-to-end behavior of the derive macro
//! using `init_from_hashmap` to avoid environment variable race conditions.

use envconfig::{EnvConfig, FromEnv, Secret};
use std::collections::HashMap;

// ============================================================================
// Basic derive tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct BasicConfig {
    #[envconfig(name = "HOST")]
    host: String,

    #[envconfig(name = "PORT")]
    port: u16,
}

#[test]
fn test_basic_derive() {
    let mut env = HashMap::new();
    env.insert("HOST".to_string(), "localhost".to_string());
    env.insert("PORT".to_string(), "8080".to_string());

    let config = BasicConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.host, "localhost");
    assert_eq!(config.port, 8080);
}

#[test]
fn test_missing_required_field() {
    let env = HashMap::new();
    let result = BasicConfig::init_from_hashmap(&env);
    assert!(result.is_err());

    let err = result.unwrap_err();
    let display = format!("{}", err);
    assert!(display.contains("Missing required"));
}

// ============================================================================
// Default value tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct DefaultConfig {
    #[envconfig(name = "HOST", default = "0.0.0.0")]
    host: String,

    #[envconfig(default = "3000")]
    port: u16,

    #[envconfig(default = "false")]
    debug: bool,
}

#[test]
fn test_default_values() {
    let env = HashMap::new();
    let config = DefaultConfig::init_from_hashmap(&env).unwrap();

    assert_eq!(config.host, "0.0.0.0");
    assert_eq!(config.port, 3000);
    assert!(!config.debug);
}

#[test]
fn test_default_override() {
    let mut env = HashMap::new();
    env.insert("HOST".to_string(), "127.0.0.1".to_string());
    env.insert("PORT".to_string(), "9090".to_string());

    let config = DefaultConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 9090);
}

// ============================================================================
// Optional field tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct OptionalConfig {
    #[envconfig(name = "REQUIRED")]
    required: String,

    #[envconfig(optional)]
    optional_field: Option<String>,

    #[envconfig(optional)]
    optional_port: Option<u16>,
}

#[test]
fn test_optional_present() {
    let mut env = HashMap::new();
    env.insert("REQUIRED".to_string(), "yes".to_string());
    env.insert("OPTIONAL_FIELD".to_string(), "hello".to_string());
    env.insert("OPTIONAL_PORT".to_string(), "4000".to_string());

    let config = OptionalConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.required, "yes");
    assert_eq!(config.optional_field, Some("hello".to_string()));
    assert_eq!(config.optional_port, Some(4000));
}

#[test]
fn test_optional_missing() {
    let mut env = HashMap::new();
    env.insert("REQUIRED".to_string(), "yes".to_string());

    let config = OptionalConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.required, "yes");
    assert_eq!(config.optional_field, None);
    assert_eq!(config.optional_port, None);
}

#[test]
fn test_optional_empty_string() {
    let mut env = HashMap::new();
    env.insert("REQUIRED".to_string(), "yes".to_string());
    env.insert("OPTIONAL_FIELD".to_string(), "".to_string());

    let config = OptionalConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.optional_field, None);
}

// ============================================================================
// Secret field tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct SecretConfig {
    #[envconfig(name = "API_KEY", secret)]
    api_key: Secret<String>,

    #[envconfig(name = "TOKEN", secret, default = "default-token")]
    token: Secret<String>,
}

#[test]
fn test_secret_fields() {
    let mut env = HashMap::new();
    env.insert("API_KEY".to_string(), "sk-12345".to_string());

    let config = SecretConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.api_key.expose(), "sk-12345");
    assert_eq!(config.token.expose(), "default-token");

    // Verify debug output is masked
    let debug = format!("{:?}", config);
    assert!(!debug.contains("sk-12345"));
    assert!(debug.contains("Secret(****)"));
}

// ============================================================================
// Prefix tests
// ============================================================================

#[derive(EnvConfig, Debug)]
#[envconfig(prefix = "DB_")]
struct PrefixedConfig {
    #[envconfig(default = "localhost")]
    host: String,

    #[envconfig(default = "5432")]
    port: u16,

    #[envconfig(name = "NAME")]
    database: String,
}

#[test]
fn test_struct_prefix() {
    let mut env = HashMap::new();
    env.insert("DB_HOST".to_string(), "db.example.com".to_string());
    env.insert("DB_NAME".to_string(), "myapp".to_string());

    let config = PrefixedConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.host, "db.example.com");
    assert_eq!(config.port, 5432);
    assert_eq!(config.database, "myapp");
}

// ============================================================================
// Nested config tests
// ============================================================================

#[derive(EnvConfig, Debug)]
#[envconfig(prefix = "CACHE_")]
struct CacheConfig {
    #[envconfig(default = "localhost")]
    host: String,

    #[envconfig(default = "6379")]
    port: u16,
}

#[derive(EnvConfig, Debug)]
struct AppWithNestedConfig {
    #[envconfig(name = "APP_NAME")]
    name: String,

    #[envconfig(nested)]
    cache: CacheConfig,
}

#[test]
fn test_nested_config() {
    let mut env = HashMap::new();
    env.insert("APP_NAME".to_string(), "myapp".to_string());
    env.insert("CACHE_HOST".to_string(), "redis.example.com".to_string());

    let config = AppWithNestedConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.name, "myapp");
    assert_eq!(config.cache.host, "redis.example.com");
    assert_eq!(config.cache.port, 6379);
}

#[test]
fn test_nested_config_uses_same_source() {
    // Verify nested configs read from the same hashmap source
    let mut env = HashMap::new();
    env.insert("APP_NAME".to_string(), "test".to_string());
    env.insert("CACHE_HOST".to_string(), "from-hashmap".to_string());
    env.insert("CACHE_PORT".to_string(), "1234".to_string());

    let config = AppWithNestedConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.cache.host, "from-hashmap");
    assert_eq!(config.cache.port, 1234);
}

// ============================================================================
// Skip field tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct SkipConfig {
    #[envconfig(name = "VALUE")]
    value: String,

    #[envconfig(skip)]
    skipped: String,

    #[envconfig(skip)]
    skipped_num: u32,
}

#[test]
fn test_skip_fields() {
    let mut env = HashMap::new();
    env.insert("VALUE".to_string(), "hello".to_string());

    let config = SkipConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.value, "hello");
    assert_eq!(config.skipped, ""); // String::default()
    assert_eq!(config.skipped_num, 0); // u32::default()
}

// ============================================================================
// Auto env name (uppercase field name) tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct AutoNameConfig {
    database_url: String,
    max_connections: u32,
}

#[test]
fn test_auto_env_name() {
    let mut env = HashMap::new();
    env.insert("DATABASE_URL".to_string(), "postgres://localhost/db".to_string());
    env.insert("MAX_CONNECTIONS".to_string(), "100".to_string());

    let config = AutoNameConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.database_url, "postgres://localhost/db");
    assert_eq!(config.max_connections, 100);
}

// ============================================================================
// Type parsing tests via derive
// ============================================================================

#[derive(EnvConfig, Debug)]
struct TypesConfig {
    #[envconfig(name = "BOOL_VAL")]
    bool_val: bool,

    #[envconfig(name = "U8_VAL")]
    u8_val: u8,

    #[envconfig(name = "I64_VAL")]
    i64_val: i64,

    #[envconfig(name = "F64_VAL")]
    f64_val: f64,

    #[envconfig(name = "CHAR_VAL")]
    char_val: char,

    #[envconfig(name = "PATH_VAL")]
    path_val: std::path::PathBuf,
}

#[test]
fn test_various_types() {
    let mut env = HashMap::new();
    env.insert("BOOL_VAL".to_string(), "yes".to_string());
    env.insert("U8_VAL".to_string(), "255".to_string());
    env.insert("I64_VAL".to_string(), "-9999".to_string());
    env.insert("F64_VAL".to_string(), "2.718".to_string());
    env.insert("CHAR_VAL".to_string(), "X".to_string());
    env.insert("PATH_VAL".to_string(), "/tmp/test".to_string());

    let config = TypesConfig::init_from_hashmap(&env).unwrap();
    assert!(config.bool_val);
    assert_eq!(config.u8_val, 255);
    assert_eq!(config.i64_val, -9999);
    #[allow(clippy::approx_constant)]
    let expected = 2.718;
    assert!((config.f64_val - expected).abs() < 0.001);
    assert_eq!(config.char_val, 'X');
    assert_eq!(config.path_val, std::path::PathBuf::from("/tmp/test"));
}

// ============================================================================
// Vec field tests
// ============================================================================

#[derive(EnvConfig, Debug)]
struct VecConfig {
    #[envconfig(name = "PORTS")]
    ports: Vec<u16>,

    #[envconfig(name = "HOSTS", default = "localhost")]
    hosts: Vec<String>,
}

#[test]
fn test_vec_fields() {
    let mut env = HashMap::new();
    env.insert("PORTS".to_string(), "80,443,8080".to_string());
    env.insert("HOSTS".to_string(), "a.com,b.com,c.com".to_string());

    let config = VecConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.ports, vec![80, 443, 8080]);
    assert_eq!(config.hosts, vec!["a.com", "b.com", "c.com"]);
}

// ============================================================================
// Parse error tests
// ============================================================================

#[test]
fn test_parse_error_invalid_port() {
    let mut env = HashMap::new();
    env.insert("HOST".to_string(), "localhost".to_string());
    env.insert("PORT".to_string(), "not-a-number".to_string());

    let result = BasicConfig::init_from_hashmap(&env);
    assert!(result.is_err());

    let err = result.unwrap_err();
    let display = format!("{}", err);
    assert!(display.contains("PORT"));
    assert!(display.contains("not-a-number"));
}

#[test]
fn test_parse_error_invalid_bool() {
    let mut env = HashMap::new();
    env.insert("BOOL_VAL".to_string(), "maybe".to_string());
    env.insert("U8_VAL".to_string(), "1".to_string());
    env.insert("I64_VAL".to_string(), "1".to_string());
    env.insert("F64_VAL".to_string(), "1.0".to_string());
    env.insert("CHAR_VAL".to_string(), "x".to_string());
    env.insert("PATH_VAL".to_string(), "/tmp".to_string());

    let result = TypesConfig::init_from_hashmap(&env);
    assert!(result.is_err());
}

// ============================================================================
// Describe / documentation tests
// ============================================================================

#[test]
fn test_describe() {
    let descriptors = BasicConfig::describe();
    assert_eq!(descriptors.len(), 2);
    assert_eq!(descriptors[0].env_name, "HOST");
    assert_eq!(descriptors[0].field_name, "host");
    assert_eq!(descriptors[1].env_name, "PORT");
}

#[test]
fn test_describe_with_defaults_and_optionals() {
    let descriptors = DefaultConfig::describe();
    assert_eq!(descriptors.len(), 3);

    let host_desc = &descriptors[0];
    assert_eq!(host_desc.env_name, "HOST");
    assert_eq!(host_desc.default, Some("0.0.0.0".to_string()));
}

#[test]
fn test_describe_prefixed() {
    let descriptors = PrefixedConfig::describe();
    assert_eq!(descriptors[0].env_name, "DB_HOST");
    assert_eq!(descriptors[2].env_name, "DB_NAME");
}

// ============================================================================
// .env file loading tests (using tempfile)
// ============================================================================

#[cfg(test)]
mod dotenv_tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    #[derive(EnvConfig, Debug)]
    struct FileConfig {
        #[envconfig(name = "FILE_VAR")]
        file_var: String,

        #[envconfig(name = "OVERRIDE_VAR", default = "default")]
        override_var: String,
    }

    #[test]
    fn test_load_from_env_file() {
        let dir = TempDir::new().unwrap();
        let env_file = dir.path().join(".env");
        let mut file = fs::File::create(&env_file).unwrap();
        writeln!(file, "FILE_VAR=from-file").unwrap();
        writeln!(file, "OVERRIDE_VAR=from-file").unwrap();

        let config = FileConfig::init_with_options(
            envconfig::LoadOptions::new()
                .with_directory(dir.path())
                .without_system_env(),
        )
        .unwrap();

        assert_eq!(config.file_var, "from-file");
        assert_eq!(config.override_var, "from-file");
    }

    #[test]
    fn test_environment_specific_file() {
        let dir = TempDir::new().unwrap();

        // Base .env
        let mut base = fs::File::create(dir.path().join(".env")).unwrap();
        writeln!(base, "FILE_VAR=base").unwrap();
        writeln!(base, "OVERRIDE_VAR=base").unwrap();

        // Production .env
        let mut prod = fs::File::create(dir.path().join(".env.production")).unwrap();
        writeln!(prod, "OVERRIDE_VAR=production").unwrap();

        let config = FileConfig::init_with_options(
            envconfig::LoadOptions::new()
                .with_directory(dir.path())
                .with_environment("production")
                .without_system_env(),
        )
        .unwrap();

        assert_eq!(config.file_var, "base");
        assert_eq!(config.override_var, "production");
    }
}

// ============================================================================
// Custom FromStr type via macro tests
// ============================================================================

#[derive(Debug, PartialEq)]
enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl std::str::FromStr for LogLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "debug" => Ok(LogLevel::Debug),
            "info" => Ok(LogLevel::Info),
            "warn" | "warning" => Ok(LogLevel::Warn),
            "error" => Ok(LogLevel::Error),
            _ => Err(format!("Unknown log level: {}", s)),
        }
    }
}

envconfig::impl_value_parser_from_str!(LogLevel, "LogLevel");

#[derive(EnvConfig, Debug)]
struct CustomTypeConfig {
    #[envconfig(name = "LOG_LEVEL", default = "info")]
    level: LogLevel,
}

#[test]
fn test_custom_type_via_macro() {
    let mut env = HashMap::new();
    env.insert("LOG_LEVEL".to_string(), "warn".to_string());

    let config = CustomTypeConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.level, LogLevel::Warn);
}

#[test]
fn test_custom_type_default() {
    let env = HashMap::new();
    let config = CustomTypeConfig::init_from_hashmap(&env).unwrap();
    assert_eq!(config.level, LogLevel::Info);
}

#[test]
fn test_custom_type_invalid() {
    let mut env = HashMap::new();
    env.insert("LOG_LEVEL".to_string(), "verbose".to_string());

    let result = CustomTypeConfig::init_from_hashmap(&env);
    assert!(result.is_err());
}
