use std::{fmt, io};

#[derive(Debug)]
pub enum ApiError {
    #[allow(dead_code)]
    AuthenticationFailed,
    General(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ApiError::AuthenticationFailed => write!(f, "Api Authentication Failed Error"),
            ApiError::General(e) => write!(f, "{}", e),
        }
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(value: reqwest::Error) -> Self {
        ApiError::General(value.to_string())
    }
}

impl From<io::Error> for ApiError {
    fn from(value: io::Error) -> Self {
        ApiError::General(value.to_string())
    }
}

impl From<url::ParseError> for ApiError {
    fn from(value: url::ParseError) -> Self {
        ApiError::General(value.to_string())
    }
}
