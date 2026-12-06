use std::fmt::{Display, Formatter};

pub type Result<T> = std::result::Result<T, CodeBoostError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBoostError {
    pub message: String,
}

impl CodeBoostError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl Display for CodeBoostError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CodeBoostError {}

impl From<std::io::Error> for CodeBoostError {
    fn from(value: std::io::Error) -> Self {
        Self::new(value.to_string())
    }
}
