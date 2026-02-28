//! Value types and wrappers for environment configuration.
//!
//! This module provides special value types like `Secret` for sensitive data.

use crate::error::Error;
use crate::parser::ValueParser;
use std::fmt;

/// A wrapper type for sensitive values that masks them in Debug output.
///
/// Use this type for API keys, passwords, tokens, and other sensitive data
/// that should not appear in logs or debug output.
///
/// # Example
///
/// ```rust
/// use envconfig::Secret;
///
/// let api_key = Secret::new(String::from("sk-12345"));
/// 
/// // Debug output is masked
/// assert_eq!(format!("{:?}", api_key), "Secret(****)");
/// 
/// // Access the actual value when needed
/// assert_eq!(api_key.expose(), "sk-12345");
/// ```
#[derive(Clone)]
pub struct Secret<T> {
    inner: T,
}

impl<T> Secret<T> {
    /// Create a new secret value.
    pub fn new(value: T) -> Self {
        Self { inner: value }
    }

    /// Expose the inner value.
    ///
    /// Use this carefully - the value should not be logged or displayed.
    pub fn expose(&self) -> &T {
        &self.inner
    }

    /// Expose the inner value mutably.
    pub fn expose_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    /// Consume the secret and return the inner value.
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Map the inner value to a new type.
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Secret<U> {
        Secret::new(f(self.inner))
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secret(****)")
    }
}

impl<T> fmt::Display for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "****")
    }
}

impl<T: PartialEq> PartialEq for Secret<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T: Eq> Eq for Secret<T> {}

impl<T: Default> Default for Secret<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: ValueParser> ValueParser for Secret<T> {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        T::parse_env_value(value, env_name, field_name).map(Secret::new)
    }

    fn type_name() -> &'static str {
        "Secret"
    }
}

impl From<String> for Secret<String> {
    fn from(s: String) -> Self {
        Secret::new(s)
    }
}

impl From<&str> for Secret<String> {
    fn from(s: &str) -> Self {
        Secret::new(s.to_string())
    }
}

/// Represents a value that was loaded from environment configuration.
///
/// This type tracks the source of the value for debugging purposes.
#[derive(Debug, Clone)]
pub struct EnvValue<T> {
    /// The actual value
    pub value: T,
    /// Where the value came from
    pub source: ValueSource,
}

/// The source of an environment value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueSource {
    /// Value came from a .env file
    DotEnv(String),
    /// Value came from system environment
    SystemEnv,
    /// Value is the default
    Default,
    /// Value was set programmatically
    Programmatic,
}

impl<T> EnvValue<T> {
    /// Create a new environment value.
    pub fn new(value: T, source: ValueSource) -> Self {
        Self { value, source }
    }

    /// Create a value from a .env file.
    pub fn from_dotenv(value: T, file: impl Into<String>) -> Self {
        Self::new(value, ValueSource::DotEnv(file.into()))
    }

    /// Create a value from system environment.
    pub fn from_system(value: T) -> Self {
        Self::new(value, ValueSource::SystemEnv)
    }

    /// Create a default value.
    pub fn from_default(value: T) -> Self {
        Self::new(value, ValueSource::Default)
    }

    /// Get a reference to the value.
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Get the source of this value.
    pub fn source(&self) -> &ValueSource {
        &self.source
    }

    /// Check if this value came from a .env file.
    pub fn is_from_dotenv(&self) -> bool {
        matches!(self.source, ValueSource::DotEnv(_))
    }

    /// Check if this value came from system environment.
    pub fn is_from_system(&self) -> bool {
        matches!(self.source, ValueSource::SystemEnv)
    }

    /// Check if this value is the default.
    pub fn is_default(&self) -> bool {
        matches!(self.source, ValueSource::Default)
    }

    /// Map the inner value to a new type.
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> EnvValue<U> {
        EnvValue {
            value: f(self.value),
            source: self.source,
        }
    }
}

impl<T> std::ops::Deref for EnvValue<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> std::ops::DerefMut for EnvValue<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

impl<T: PartialEq> PartialEq for EnvValue<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T: Eq> Eq for EnvValue<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secret_debug() {
        let secret = Secret::new("my-api-key");
        assert_eq!(format!("{:?}", secret), "Secret(****)");
    }

    #[test]
    fn test_secret_display() {
        let secret = Secret::new("my-api-key");
        assert_eq!(format!("{}", secret), "****");
    }

    #[test]
    fn test_secret_expose() {
        let secret = Secret::new("my-api-key");
        assert_eq!(secret.expose(), &"my-api-key");
    }

    #[test]
    fn test_secret_equality() {
        let secret1 = Secret::new("key");
        let secret2 = Secret::new("key");
        let secret3 = Secret::new("different");
        
        assert_eq!(secret1, secret2);
        assert_ne!(secret1, secret3);
    }

    #[test]
    fn test_secret_parse() {
        let result = Secret::<String>::parse_env_value("secret-value", "API_KEY", "api_key").unwrap();
        assert_eq!(result.expose(), "secret-value");
    }

    #[test]
    fn test_env_value_source() {
        let val = EnvValue::from_dotenv("test", ".env");
        assert!(val.is_from_dotenv());
        assert!(!val.is_from_system());
        
        let val = EnvValue::from_system("test");
        assert!(val.is_from_system());
        assert!(!val.is_from_dotenv());
        
        let val = EnvValue::from_default("test");
        assert!(val.is_default());
    }

    #[test]
    fn test_env_value_deref() {
        let val = EnvValue::new(String::from("hello"), ValueSource::Default);
        assert_eq!(val.len(), 5); // Using String's len() via deref
    }
}
