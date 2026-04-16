use std::{fmt, io};

#[derive(Debug)]
pub enum AppError {
    DatabaseError,
    NotFoundError,
}

pub enum DbError {
    RowNotFound,
    General,
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DbError::RowNotFound => write!(f, "Row Not Found"),
            DbError::General => write!(f, "Database Error"),
        }
    }
}

#[derive(Debug)]
pub enum ApiError {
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
