//! Environment loader for reading .env files and environment variables.
//!
//! This module handles loading configuration from multiple sources in priority order.

use crate::error::Error;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Options for loading environment configuration.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// Base directory to look for .env files
    pub directory: Option<PathBuf>,
    /// Environment name (e.g., "production", "development")
    pub environment: Option<String>,
    /// Whether to load from .env files
    pub load_dotenv: bool,
    /// Whether to use system environment variables
    pub use_system_env: bool,
    /// List of specific .env files to load (in order)
    pub files: Vec<PathBuf>,
    /// Whether to fail if .env file is not found
    pub require_dotenv: bool,
    /// Custom key-value source (useful for testing)
    pub custom_source: Option<HashMap<String, String>>,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            directory: None,
            environment: None,
            load_dotenv: true,
            use_system_env: true,
            files: Vec::new(),
            require_dotenv: false,
            custom_source: None,
        }
    }
}

impl LoadOptions {
    /// Create new options with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the base directory for .env files.
    pub fn with_directory(mut self, dir: impl AsRef<Path>) -> Self {
        self.directory = Some(dir.as_ref().to_path_buf());
        self
    }

    /// Set the environment name.
    pub fn with_environment(mut self, env: impl Into<String>) -> Self {
        self.environment = Some(env.into());
        self
    }

    /// Add a specific .env file to load.
    pub fn with_file(mut self, file: impl AsRef<Path>) -> Self {
        self.files.push(file.as_ref().to_path_buf());
        self
    }

    /// Disable loading from .env files.
    pub fn without_dotenv(mut self) -> Self {
        self.load_dotenv = false;
        self
    }

    /// Disable using system environment variables.
    pub fn without_system_env(mut self) -> Self {
        self.use_system_env = false;
        self
    }

    /// Require that .env file exists.
    pub fn require_dotenv(mut self) -> Self {
        self.require_dotenv = true;
        self
    }

    /// Use a custom HashMap as the source of environment variables.
    ///
    /// When set, this disables .env file loading and system environment variables,
    /// using only the provided HashMap. This is ideal for testing.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use std::collections::HashMap;
    ///
    /// let mut env = HashMap::new();
    /// env.insert("PORT".to_string(), "8080".to_string());
    ///
    /// let config = Config::init_with_options(
    ///     LoadOptions::new().with_hashmap(env)
    /// )?;
    /// ```
    pub fn with_hashmap(mut self, map: HashMap<String, String>) -> Self {
        self.custom_source = Some(map);
        self.load_dotenv = false;
        self.use_system_env = false;
        self
    }
}

/// Environment loader for reading configuration from multiple sources.
#[derive(Debug)]
pub struct EnvLoader {
    /// Loaded environment variables
    values: HashMap<String, String>,
    /// Files that were loaded
    loaded_files: Vec<PathBuf>,
}

impl EnvLoader {
    /// Create a new empty loader.
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
            loaded_files: Vec::new(),
        }
    }

    /// Load environment with default options.
    pub fn load() -> Result<Self, Error> {
        Self::load_with_options(LoadOptions::default())
    }

    /// Load environment with specific options.
    pub fn load_with_options(options: LoadOptions) -> Result<Self, Error> {
        let mut loader = Self::new();

        // Load custom source if provided
        if let Some(map) = &options.custom_source {
            for (key, value) in map {
                loader.values.insert(key.clone(), value.clone());
            }
        }
        
        // Determine base directory
        let base_dir = options.directory.clone().unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        });

        // Load .env files if enabled
        if options.load_dotenv {
            // Build list of files to load (in priority order - later overrides earlier)
            let mut files_to_load = Vec::new();
            
            if options.files.is_empty() {
                // Default loading order
                files_to_load.push(base_dir.join(".env"));
                files_to_load.push(base_dir.join(".env.local"));
                
                if let Some(ref env) = options.environment {
                    files_to_load.push(base_dir.join(format!(".env.{}", env)));
                    files_to_load.push(base_dir.join(format!(".env.{}.local", env)));
                }
            } else {
                files_to_load.extend(options.files.clone());
            }

            // Load each file
            let mut found_any = false;
            for file in files_to_load {
                if file.exists() {
                    loader.load_file(&file)?;
                    found_any = true;
                }
            }

            if options.require_dotenv && !found_any {
                return Err(Error::io_error(
                    base_dir.join(".env").display().to_string(),
                    std::io::Error::new(std::io::ErrorKind::NotFound, "No .env file found"),
                ));
            }
        }

        // Load system environment variables (highest priority)
        if options.use_system_env {
            for (key, value) in std::env::vars() {
                loader.values.insert(key, value);
            }
        }

        Ok(loader)
    }

    /// Load a single .env file.
    fn load_file(&mut self, path: &Path) -> Result<(), Error> {
        let content = fs::read_to_string(path)
            .map_err(|e| Error::io_error(path.display().to_string(), e))?;
        
        self.parse_dotenv(&content, path)?;
        self.loaded_files.push(path.to_path_buf());
        
        Ok(())
    }

    /// Parse .env file content.
    fn parse_dotenv(&mut self, content: &str, _path: &Path) -> Result<(), Error> {
        for (line_num, line) in content.lines().enumerate() {
            let line = line.trim();
            
            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Handle export prefix
            let line = line.strip_prefix("export ").unwrap_or(line);

            // Find the = separator
            let Some(eq_pos) = line.find('=') else {
                return Err(Error::dotenv_parse_error(
                    line_num + 1,
                    format!("Expected '=' in line: {}", line),
                ));
            };

            let key = line[..eq_pos].trim().to_string();
            let mut value = line[eq_pos + 1..].trim().to_string();

            // Handle quoted values
            value = Self::unquote_value(&value);
            
            // Handle variable substitution
            value = self.substitute_variables(&value);

            self.values.insert(key, value);
        }

        Ok(())
    }

    /// Remove quotes from a value.
    fn unquote_value(value: &str) -> String {
        let value = value.trim();
        
        // Double quotes
        if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
            return value[1..value.len() - 1]
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\");
        }
        
        // Single quotes (no escape processing)
        if value.starts_with('\'') && value.ends_with('\'') && value.len() >= 2 {
            return value[1..value.len() - 1].to_string();
        }

        // Remove inline comments for unquoted values
        if let Some(comment_pos) = value.find(" #") {
            return value[..comment_pos].trim().to_string();
        }

        value.to_string()
    }

    /// Substitute variables in a value.
    fn substitute_variables(&self, value: &str) -> String {
        let mut result = value.to_string();
        
        // Handle ${VAR} syntax
        while let Some(start) = result.find("${") {
            if let Some(end) = result[start..].find('}') {
                let var_name = &result[start + 2..start + end];
                let replacement = self.get(var_name)
                    .or_else(|| std::env::var(var_name).ok())
                    .unwrap_or_default();
                result = format!("{}{}{}", &result[..start], replacement, &result[start + end + 1..]);
            } else {
                break;
            }
        }

        // Handle $VAR syntax (simple form)
        let mut i = 0;
        while i < result.len() {
            if result[i..].starts_with('$') && !result[i..].starts_with("${") {
                // Check if it's escaped
                if i > 0 && result.as_bytes()[i - 1] == b'\\' {
                    result = format!("{}{}", &result[..i - 1], &result[i..]);
                    continue;
                }
                
                // Find the end of the variable name
                let var_start = i + 1;
                let var_end = result[var_start..]
                    .find(|c: char| !c.is_alphanumeric() && c != '_')
                    .map(|pos| var_start + pos)
                    .unwrap_or(result.len());
                
                if var_end > var_start {
                    let var_name = &result[var_start..var_end];
                    let replacement = self.get(var_name)
                        .or_else(|| std::env::var(var_name).ok())
                        .unwrap_or_default();
                    result = format!("{}{}{}", &result[..i], replacement, &result[var_end..]);
                    i += replacement.len();
                    continue;
                }
            }
            i += 1;
        }

        result
    }

    /// Get a value by key.
    pub fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    /// Get a value or return an error.
    pub fn require(&self, key: &str) -> Result<String, Error> {
        self.get(key).ok_or_else(|| {
            Error::missing_field(key, key, "String")
        })
    }

    /// Check if a key exists.
    pub fn contains(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    /// Get all loaded values.
    pub fn all(&self) -> &HashMap<String, String> {
        &self.values
    }

    /// Get the list of loaded files.
    pub fn loaded_files(&self) -> &[PathBuf] {
        &self.loaded_files
    }

    /// Set a value (useful for testing).
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }
}

impl Default for EnvLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_env_file(dir: &Path, name: &str, content: &str) -> PathBuf {
        let path = dir.join(name);
        let mut file = fs::File::create(&path).unwrap();
        write!(file, "{}", content).unwrap();
        path
    }

    #[test]
    fn test_parse_simple() {
        let mut loader = EnvLoader::new();
        loader.parse_dotenv("KEY=value\nANOTHER=test", Path::new(".env")).unwrap();
        
        assert_eq!(loader.get("KEY"), Some("value".to_string()));
        assert_eq!(loader.get("ANOTHER"), Some("test".to_string()));
    }

    #[test]
    fn test_parse_quoted() {
        let mut loader = EnvLoader::new();
        loader.parse_dotenv(r#"
DOUBLE="hello world"
SINGLE='hello world'
ESCAPED="line1\nline2"
        "#, Path::new(".env")).unwrap();
        
        assert_eq!(loader.get("DOUBLE"), Some("hello world".to_string()));
        assert_eq!(loader.get("SINGLE"), Some("hello world".to_string()));
        assert_eq!(loader.get("ESCAPED"), Some("line1\nline2".to_string()));
    }

    #[test]
    fn test_parse_comments() {
        let mut loader = EnvLoader::new();
        loader.parse_dotenv(r#"
# This is a comment
KEY=value # inline comment
ANOTHER=test
        "#, Path::new(".env")).unwrap();
        
        assert_eq!(loader.get("KEY"), Some("value".to_string()));
        assert!(loader.get("# This is a comment").is_none());
    }

    #[test]
    fn test_variable_substitution() {
        let mut loader = EnvLoader::new();
        loader.parse_dotenv(r#"
BASE=/home/user
PATH_VAR=${BASE}/bin
SIMPLE=$BASE/lib
        "#, Path::new(".env")).unwrap();
        
        assert_eq!(loader.get("PATH_VAR"), Some("/home/user/bin".to_string()));
        assert_eq!(loader.get("SIMPLE"), Some("/home/user/lib".to_string()));
    }

    #[test]
    fn test_export_prefix() {
        let mut loader = EnvLoader::new();
        loader.parse_dotenv("export MY_VAR=hello", Path::new(".env")).unwrap();
        
        assert_eq!(loader.get("MY_VAR"), Some("hello".to_string()));
    }

    #[test]
    fn test_load_multiple_files() {
        let dir = TempDir::new().unwrap();
        
        create_env_file(dir.path(), ".env", "BASE=one\nSHARED=base");
        create_env_file(dir.path(), ".env.local", "LOCAL=two\nSHARED=local");
        
        let loader = EnvLoader::load_with_options(
            LoadOptions::new()
                .with_directory(dir.path())
                .without_system_env()
        ).unwrap();
        
        assert_eq!(loader.get("BASE"), Some("one".to_string()));
        assert_eq!(loader.get("LOCAL"), Some("two".to_string()));
        // Local should override base
        assert_eq!(loader.get("SHARED"), Some("local".to_string()));
    }

    #[test]
    fn test_environment_specific_files() {
        let dir = TempDir::new().unwrap();
        
        create_env_file(dir.path(), ".env", "MODE=default");
        create_env_file(dir.path(), ".env.production", "MODE=production");
        
        let loader = EnvLoader::load_with_options(
            LoadOptions::new()
                .with_directory(dir.path())
                .with_environment("production")
                .without_system_env()
        ).unwrap();
        
        assert_eq!(loader.get("MODE"), Some("production".to_string()));
    }
}
