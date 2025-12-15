use thiserror::Error;

/// Domain-level errors for the authentication service
#[derive(Debug, Error)]
pub enum DomainError {
    // Authentication errors
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Invalid token")]
    InvalidToken,

    #[error("Token expired")]
    TokenExpired,

    // User errors
    #[error("User not found")]
    UserNotFound,

    #[error("User already exists with email: {0}")]
    UserAlreadyExists(String),

    // Validation errors
    #[error("Invalid email format")]
    InvalidEmail,

    #[error("Password too weak: {0}")]
    WeakPassword(String),

    // Infrastructure errors
    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl DomainError {
    /// Check if this error should be exposed to the client
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            DomainError::InvalidCredentials
                | DomainError::InvalidToken
                | DomainError::TokenExpired
                | DomainError::UserNotFound
                | DomainError::UserAlreadyExists(_)
                | DomainError::InvalidEmail
                | DomainError::WeakPassword(_)
        )
    }

    /// Get HTTP status code for this error
    pub fn status_code(&self) -> u16 {
        match self {
            DomainError::InvalidCredentials => 401,
            DomainError::InvalidToken => 401,
            DomainError::TokenExpired => 401,
            DomainError::UserNotFound => 404,
            DomainError::UserAlreadyExists(_) => 409,
            DomainError::InvalidEmail => 400,
            DomainError::WeakPassword(_) => 400,
            DomainError::DatabaseError(_) => 500,
            DomainError::InternalError(_) => 500,
        }
    }
}
