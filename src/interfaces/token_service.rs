use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::DomainError;

/// Claims embedded in JWT tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    /// Subject (user ID)
    pub sub: Uuid,
    /// User email
    pub email: String,
    /// Expiration time (Unix timestamp)
    pub exp: i64,
    /// Issued at (Unix timestamp)
    pub iat: i64,
}

/// Token service abstraction for JWT operations
#[async_trait]
pub trait TokenService: Send + Sync {
    /// Generate an access token for a user
    fn generate_token(&self, user_id: Uuid, email: &str) -> Result<String, DomainError>;

    /// Validate a token and return the claims if valid
    fn validate_token(&self, token: &str) -> Result<TokenClaims, DomainError>;
}
