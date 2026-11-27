//! Substitution of `{{name}}` placeholders with environment variables.

mod request;
mod text;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

pub use request::resolve_request;
pub use text::resolve;

/// Variables of the active environment. Same type as `Environment::variables`.
pub type Variables = BTreeMap<String, String>;

#[derive(Debug, PartialEq, Eq)]
pub enum VariableError {
    /// The text uses `{{name}}` but the environment has no such variable.
    Undefined(String),
}

impl fmt::Display for VariableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undefined(name) => write!(f, "variable `{name}` is not defined"),
        }
    }
}

impl Error for VariableError {}
