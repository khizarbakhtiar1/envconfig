//! Error types for envconfig.
//!
//! This module provides detailed error types with excellent error messages
//! that help users quickly identify and fix configuration issues.

use std::fmt;
use thiserror::Error;

/// The main error type for envconfig operations.
#[derive(Error, Debug)]
pub struct Error {
    /// The kind of error that occurred
    pub kind: ErrorKind,
    /// Optional source error
    #[source]
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::MissingField(field_error) => {
                writeln!(f)?;
                writeln!(f, "╭─────────────────────────────────────────────────────────────╮")?;
                writeln!(f, "│ [ERR] Missing required environment variable                │")?;
                writeln!(f, "╰─────────────────────────────────────────────────────────────╯")?;
                writeln!(f)?;
                writeln!(f, "  Variable: {}", field_error.env_name)?;
                writeln!(f, "  Field:    {}", field_error.field_name)?;
                writeln!(f, "  Type:     {}", field_error.expected_type)?;
                writeln!(f)?;
                
                if let Some(desc) = &field_error.description {
                    writeln!(f, "  Description: {}", desc)?;
                    writeln!(f)?;
                }
                
                writeln!(f, "  Hint: To fix this, set the environment variable:")?;
                writeln!(f)?;
                writeln!(f, "     export {}=\"<value>\"", field_error.env_name)?;
                writeln!(f)?;
                writeln!(f, "  Or add it to your .env file:")?;
                writeln!(f)?;
                writeln!(f, "     {}=<value>", field_error.env_name)?;
                
                Ok(())
            }
            ErrorKind::ParseError(field_error) => {
                writeln!(f)?;
                writeln!(f, "╭─────────────────────────────────────────────────────────────╮")?;
                writeln!(f, "│ [ERR] Failed to parse environment variable                 │")?;
                writeln!(f, "╰─────────────────────────────────────────────────────────────╯")?;
                writeln!(f)?;
                writeln!(f, "  Variable: {}", field_error.env_name)?;
                writeln!(f, "  Value:    {:?}", field_error.value.as_deref().unwrap_or("<not set>"))?;
                writeln!(f, "  Expected: {}", field_error.expected_type)?;
                writeln!(f)?;
                
                if let Some(msg) = &field_error.message {
                    writeln!(f, "  Error: {}", msg)?;
                    writeln!(f)?;
                }
                
                // Provide type-specific suggestions
                match field_error.expected_type.as_str() {
                    "bool" => {
                        writeln!(f, "  Hint: Valid boolean values: true, false, 1, 0, yes, no")?;
                    }
                    "u16" | "u32" | "u64" | "usize" => {
                        writeln!(f, "  Hint: Expected a positive integer (e.g., 8080, 1024)")?;
                    }
                    "i16" | "i32" | "i64" | "isize" => {
                        writeln!(f, "  Hint: Expected an integer (e.g., -1, 0, 42)")?;
                    }
                    "f32" | "f64" => {
                        writeln!(f, "  Hint: Expected a number (e.g., 3.14, -0.5, 100)")?;
                    }
                    _ => {}
                }
                
                Ok(())
            }
            ErrorKind::ValidationError(field_error) => {
                writeln!(f)?;
                writeln!(f, "╭─────────────────────────────────────────────────────────────╮")?;
                writeln!(f, "│ [ERR] Validation failed for environment variable          │")?;
                writeln!(f, "╰─────────────────────────────────────────────────────────────╯")?;
                writeln!(f)?;
                writeln!(f, "  Variable: {}", field_error.env_name)?;
                
                if let Some(msg) = &field_error.message {
                    writeln!(f, "  Error: {}", msg)?;
                }
                
                Ok(())
            }
            ErrorKind::IoError(path) => {
                write!(f, "Failed to read configuration file: {}", path)
            }
            ErrorKind::DotEnvParseError { line, message } => {
                writeln!(f)?;
                writeln!(f, "╭─────────────────────────────────────────────────────────────╮")?;
                writeln!(f, "│ [ERR] Failed to parse .env file                            │")?;
                writeln!(f, "╰─────────────────────────────────────────────────────────────╯")?;
                writeln!(f)?;
                writeln!(f, "  Line {}: {}", line, message)?;
                writeln!(f)?;
                writeln!(f, "  Hint: Each line should be in the format: KEY=value")?;
                
                Ok(())
            }
            ErrorKind::Multiple(errors) => {
                writeln!(f)?;
                writeln!(f, "╭─────────────────────────────────────────────────────────────╮")?;
                writeln!(f, "│ [ERR] Multiple configuration errors                        │")?;
                writeln!(f, "╰─────────────────────────────────────────────────────────────╯")?;
                writeln!(f)?;
                writeln!(f, "  Found {} error(s):", errors.len())?;
                writeln!(f)?;
                
                for (i, err) in errors.iter().enumerate() {
                    writeln!(f, "  {}. {}: {}", i + 1, err.env_name, 
                           err.message.as_deref().unwrap_or("unknown error"))?;
                }
                
                Ok(())
            }
        }
    }
}

impl Error {
    /// Create a new error with the given kind.
    pub fn new(kind: ErrorKind) -> Self {
        Self { kind, source: None }
    }

    /// Create a missing field error.
    pub fn missing_field(env_name: impl Into<String>, field_name: impl Into<String>, expected_type: impl Into<String>) -> Self {
        Self::new(ErrorKind::MissingField(Box::new(FieldError {
            env_name: env_name.into(),
            field_name: field_name.into(),
            expected_type: expected_type.into(),
            value: None,
            message: None,
            description: None,
        })))
    }

    /// Create a parse error.
    pub fn parse_error(
        env_name: impl Into<String>,
        field_name: impl Into<String>,
        expected_type: impl Into<String>,
        value: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::new(ErrorKind::ParseError(Box::new(FieldError {
            env_name: env_name.into(),
            field_name: field_name.into(),
            expected_type: expected_type.into(),
            value: Some(value.into()),
            message: Some(message.into()),
            description: None,
        })))
    }

    /// Create a validation error.
    pub fn validation_error(env_name: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ValidationError(Box::new(FieldError {
            env_name: env_name.into(),
            field_name: String::new(),
            expected_type: String::new(),
            value: None,
            message: Some(message.into()),
            description: None,
        })))
    }

    /// Create an I/O error.
    pub fn io_error(path: impl Into<String>, source: std::io::Error) -> Self {
        Self {
            kind: ErrorKind::IoError(path.into()),
            source: Some(Box::new(source)),
        }
    }

    /// Create a .env parse error.
    pub fn dotenv_parse_error(line: usize, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::DotEnvParseError {
            line,
            message: message.into(),
        })
    }

    /// Create an error with multiple field errors.
    pub fn multiple(errors: Vec<FieldError>) -> Self {
        Self::new(ErrorKind::Multiple(errors))
    }

    /// Add description to the error (if it's a field error).
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        match &mut self.kind {
            ErrorKind::MissingField(fe) | ErrorKind::ParseError(fe) | ErrorKind::ValidationError(fe) => {
                fe.description = Some(desc.into());
            }
            _ => {}
        }
        self
    }
}

/// The kind of configuration error.
#[derive(Debug)]
pub enum ErrorKind {
    /// A required field is missing.
    MissingField(Box<FieldError>),
    /// Failed to parse a field value.
    ParseError(Box<FieldError>),
    /// Validation failed for a field.
    ValidationError(Box<FieldError>),
    /// I/O error reading a file.
    IoError(String),
    /// Error parsing .env file.
    DotEnvParseError {
        /// Line number where the error occurred
        line: usize,
        /// Error message
        message: String,
    },
    /// Multiple errors occurred.
    Multiple(Vec<FieldError>),
}

/// Detailed information about a field error.
#[derive(Debug, Clone)]
pub struct FieldError {
    /// The environment variable name.
    pub env_name: String,
    /// The Rust field name.
    pub field_name: String,
    /// The expected type.
    pub expected_type: String,
    /// The actual value (if available).
    pub value: Option<String>,
    /// Additional error message.
    pub message: Option<String>,
    /// Field description from documentation.
    pub description: Option<String>,
}

impl FieldError {
    /// Create a new field error.
    pub fn new(env_name: impl Into<String>, field_name: impl Into<String>) -> Self {
        Self {
            env_name: env_name.into(),
            field_name: field_name.into(),
            expected_type: String::new(),
            value: None,
            message: None,
            description: None,
        }
    }

    /// Set the expected type.
    pub fn with_type(mut self, ty: impl Into<String>) -> Self {
        self.expected_type = ty.into();
        self
    }

    /// Set the actual value.
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Set the error message.
    pub fn with_message(mut self, msg: impl Into<String>) -> Self {
        self.message = Some(msg.into());
        self
    }

    /// Set the description.
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_missing_field_error_display() {
        let err = Error::missing_field("DATABASE_URL", "database_url", "String");
        let display = format!("{}", err);
        
        assert!(display.contains("DATABASE_URL"));
        assert!(display.contains("Missing required"));
    }

    #[test]
    fn test_parse_error_display() {
        let err = Error::parse_error("PORT", "port", "u16", "not_a_number", "invalid digit");
        let display = format!("{}", err);
        
        assert!(display.contains("PORT"));
        assert!(display.contains("not_a_number"));
    }

    #[test]
    fn test_multiple_errors() {
        let errors = vec![
            FieldError::new("VAR1", "var1").with_message("missing"),
            FieldError::new("VAR2", "var2").with_message("invalid"),
        ];
        let err = Error::multiple(errors);
        let display = format!("{}", err);
        
        assert!(display.contains("2 error(s)"));
        assert!(display.contains("VAR1"));
        assert!(display.contains("VAR2"));
    }
}
