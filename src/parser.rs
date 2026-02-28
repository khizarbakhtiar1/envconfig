//! Value parsing for converting environment variable strings to typed values.
//!
//! This module provides the `ValueParser` trait and implementations for common types.

use crate::error::Error;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

/// Trait for parsing environment variable values into typed values.
///
/// This trait is implemented for common types and can be implemented
/// for custom types to enable their use in configuration structs.
///
/// # Example
///
/// ```rust
/// use envconfig::ValueParser;
///
/// // Built-in types work automatically
/// let port: u16 = u16::parse_env_value("8080", "PORT", "port").unwrap();
/// assert_eq!(port, 8080);
///
/// let flag: bool = bool::parse_env_value("true", "DEBUG", "debug").unwrap();
/// assert!(flag);
/// ```
pub trait ValueParser: Sized {
    /// Parse a string value into this type.
    ///
    /// # Arguments
    ///
    /// * `value` - The string value to parse
    /// * `env_name` - The environment variable name (for error messages)
    /// * `field_name` - The Rust field name (for error messages)
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error>;

    /// Get the type name for error messages.
    fn type_name() -> &'static str;
}

// Implementation for String
impl ValueParser for String {
    fn parse_env_value(value: &str, _env_name: &str, _field_name: &str) -> Result<Self, Error> {
        Ok(value.to_string())
    }

    fn type_name() -> &'static str {
        "String"
    }
}

// Implementation for bool with flexible parsing
impl ValueParser for bool {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        match value.to_lowercase().as_str() {
            "true" | "1" | "yes" | "on" | "enabled" => Ok(true),
            "false" | "0" | "no" | "off" | "disabled" => Ok(false),
            _ => Err(Error::parse_error(
                env_name,
                field_name,
                "bool",
                value,
                format!("Invalid boolean value '{}'. Expected: true, false, 1, 0, yes, no", value),
            )),
        }
    }

    fn type_name() -> &'static str {
        "bool"
    }
}

// Macro to implement ValueParser for numeric types
macro_rules! impl_value_parser_numeric {
    ($($ty:ty),*) => {
        $(
            impl ValueParser for $ty {
                fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
                    value.trim().parse::<$ty>().map_err(|e| {
                        Error::parse_error(
                            env_name,
                            field_name,
                            stringify!($ty),
                            value,
                            e.to_string(),
                        )
                    })
                }

                fn type_name() -> &'static str {
                    stringify!($ty)
                }
            }
        )*
    };
}

impl_value_parser_numeric!(i8, i16, i32, i64, i128, isize);
impl_value_parser_numeric!(u8, u16, u32, u64, u128, usize);
impl_value_parser_numeric!(f32, f64);

// Implementation for char
impl ValueParser for char {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        let mut chars = value.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Ok(c),
            _ => Err(Error::parse_error(
                env_name,
                field_name,
                "char",
                value,
                "Expected a single character".to_string(),
            )),
        }
    }

    fn type_name() -> &'static str {
        "char"
    }
}

// Implementation for PathBuf
impl ValueParser for PathBuf {
    fn parse_env_value(value: &str, _env_name: &str, _field_name: &str) -> Result<Self, Error> {
        Ok(PathBuf::from(value))
    }

    fn type_name() -> &'static str {
        "PathBuf"
    }
}

// Implementation for IP addresses
impl ValueParser for IpAddr {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        value.parse().map_err(|e: std::net::AddrParseError| {
            Error::parse_error(env_name, field_name, "IpAddr", value, e.to_string())
        })
    }

    fn type_name() -> &'static str {
        "IpAddr"
    }
}

impl ValueParser for Ipv4Addr {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        value.parse().map_err(|e: std::net::AddrParseError| {
            Error::parse_error(env_name, field_name, "Ipv4Addr", value, e.to_string())
        })
    }

    fn type_name() -> &'static str {
        "Ipv4Addr"
    }
}

impl ValueParser for Ipv6Addr {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        value.parse().map_err(|e: std::net::AddrParseError| {
            Error::parse_error(env_name, field_name, "Ipv6Addr", value, e.to_string())
        })
    }

    fn type_name() -> &'static str {
        "Ipv6Addr"
    }
}

impl ValueParser for SocketAddr {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        value.parse().map_err(|e: std::net::AddrParseError| {
            Error::parse_error(env_name, field_name, "SocketAddr", value, e.to_string())
        })
    }

    fn type_name() -> &'static str {
        "SocketAddr"
    }
}

// Implementation for Duration (supports various formats)
impl ValueParser for Duration {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        parse_duration(value).ok_or_else(|| {
            Error::parse_error(
                env_name,
                field_name,
                "Duration",
                value,
                "Invalid duration format. Examples: 30s, 5m, 1h, 100ms".to_string(),
            )
        })
    }

    fn type_name() -> &'static str {
        "Duration"
    }
}

/// Parse a duration string like "30s", "5m", "1h", "100ms"
fn parse_duration(s: &str) -> Option<Duration> {
    let s = s.trim();
    
    // Try parsing as plain seconds
    if let Ok(secs) = s.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }

    // Parse with suffix
    let (num_str, unit) = if let Some(stripped) = s.strip_suffix("ms") {
        (stripped, "ms")
    } else if let Some(stripped) = s.strip_suffix('s') {
        (stripped, "s")
    } else if let Some(stripped) = s.strip_suffix('m') {
        (stripped, "m")
    } else if let Some(stripped) = s.strip_suffix('h') {
        (stripped, "h")
    } else if let Some(stripped) = s.strip_suffix('d') {
        (stripped, "d")
    } else {
        return None;
    };

    let num: u64 = num_str.trim().parse().ok()?;

    Some(match unit {
        "ms" => Duration::from_millis(num),
        "s" => Duration::from_secs(num),
        "m" => Duration::from_secs(num * 60),
        "h" => Duration::from_secs(num * 60 * 60),
        "d" => Duration::from_secs(num * 60 * 60 * 24),
        _ => return None,
    })
}

// Implementation for Option<T>
impl<T: ValueParser> ValueParser for Option<T> {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        if value.is_empty() {
            Ok(None)
        } else {
            T::parse_env_value(value, env_name, field_name).map(Some)
        }
    }

    fn type_name() -> &'static str {
        "Option"
    }
}

// Implementation for Vec<T> (comma-separated)
impl<T: ValueParser> ValueParser for Vec<T> {
    fn parse_env_value(value: &str, env_name: &str, field_name: &str) -> Result<Self, Error> {
        if value.trim().is_empty() {
            return Ok(Vec::new());
        }

        value
            .split(',')
            .map(|s| T::parse_env_value(s.trim(), env_name, field_name))
            .collect()
    }

    fn type_name() -> &'static str {
        "Vec"
    }
}

/// Convenience macro to implement `ValueParser` for types that implement `FromStr`.
///
/// This is useful for custom types or types from other crates that already
/// implement `std::str::FromStr`.
///
/// # Example
///
/// ```rust
/// use envconfig::impl_value_parser_from_str;
///
/// #[derive(Debug, PartialEq)]
/// enum Color {
///     Red,
///     Green,
///     Blue,
/// }
///
/// impl std::str::FromStr for Color {
///     type Err = String;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         match s.to_lowercase().as_str() {
///             "red" => Ok(Color::Red),
///             "green" => Ok(Color::Green),
///             "blue" => Ok(Color::Blue),
///             _ => Err(format!("Unknown color: {}", s)),
///         }
///     }
/// }
///
/// impl_value_parser_from_str!(Color, "Color");
///
/// // Now Color can be used in EnvConfig structs
/// let color = <Color as envconfig::ValueParser>::parse_env_value("red", "COLOR", "color").unwrap();
/// assert_eq!(color, Color::Red);
/// ```
#[macro_export]
macro_rules! impl_value_parser_from_str {
    ($ty:ty, $name:expr) => {
        impl $crate::ValueParser for $ty {
            fn parse_env_value(
                value: &str,
                env_name: &str,
                field_name: &str,
            ) -> ::std::result::Result<Self, $crate::Error> {
                value.parse::<$ty>().map_err(|e| {
                    $crate::Error::parse_error(
                        env_name,
                        field_name,
                        $name,
                        value,
                        e.to_string(),
                    )
                })
            }

            fn type_name() -> &'static str {
                $name
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_string() {
        let result = String::parse_env_value("hello world", "VAR", "field").unwrap();
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_parse_bool() {
        assert!(bool::parse_env_value("true", "VAR", "field").unwrap());
        assert!(bool::parse_env_value("1", "VAR", "field").unwrap());
        assert!(bool::parse_env_value("yes", "VAR", "field").unwrap());
        assert!(bool::parse_env_value("on", "VAR", "field").unwrap());
        
        assert!(!bool::parse_env_value("false", "VAR", "field").unwrap());
        assert!(!bool::parse_env_value("0", "VAR", "field").unwrap());
        assert!(!bool::parse_env_value("no", "VAR", "field").unwrap());
        assert!(!bool::parse_env_value("off", "VAR", "field").unwrap());
    }

    #[test]
    fn test_parse_integers() {
        assert_eq!(u16::parse_env_value("8080", "PORT", "port").unwrap(), 8080);
        assert_eq!(i32::parse_env_value("-42", "VAR", "field").unwrap(), -42);
        assert_eq!(u64::parse_env_value("1000000", "VAR", "field").unwrap(), 1000000);
    }

    #[test]
    fn test_parse_floats() {
        let parsed_f64 = f64::parse_env_value("3.14", "VAR", "field").unwrap();
        #[allow(clippy::approx_constant)]
        let expected_f64 = 3.14_f64;
        assert!((parsed_f64 - expected_f64).abs() < 0.001);
        let parsed_f32 = f32::parse_env_value("-0.5", "VAR", "field").unwrap();
        assert!((parsed_f32 + 0.5_f32).abs() < 0.001);
    }

    #[test]
    fn test_parse_duration() {
        assert_eq!(Duration::parse_env_value("30s", "VAR", "field").unwrap(), Duration::from_secs(30));
        assert_eq!(Duration::parse_env_value("5m", "VAR", "field").unwrap(), Duration::from_secs(300));
        assert_eq!(Duration::parse_env_value("1h", "VAR", "field").unwrap(), Duration::from_secs(3600));
        assert_eq!(Duration::parse_env_value("100ms", "VAR", "field").unwrap(), Duration::from_millis(100));
    }

    #[test]
    fn test_parse_vec() {
        let result: Vec<u16> = Vec::parse_env_value("1, 2, 3, 4", "PORTS", "ports").unwrap();
        assert_eq!(result, vec![1, 2, 3, 4]);

        let result: Vec<String> = Vec::parse_env_value("a,b,c", "VAR", "field").unwrap();
        assert_eq!(result, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_parse_option() {
        let result: Option<u16> = Option::parse_env_value("8080", "PORT", "port").unwrap();
        assert_eq!(result, Some(8080));

        let result: Option<u16> = Option::parse_env_value("", "PORT", "port").unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_ip_addr() {
        let result: IpAddr = IpAddr::parse_env_value("127.0.0.1", "HOST", "host").unwrap();
        assert_eq!(result, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
    }

    #[test]
    fn test_parse_socket_addr() {
        let result: SocketAddr = SocketAddr::parse_env_value("127.0.0.1:8080", "ADDR", "addr").unwrap();
        assert_eq!(result.port(), 8080);
    }

    #[test]
    fn test_parse_error_message() {
        let result = u16::parse_env_value("not_a_number", "PORT", "port");
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = format!("{}", err);
        assert!(msg.contains("PORT"));
    }
}
