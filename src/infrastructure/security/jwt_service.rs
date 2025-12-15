use async_trait::async_trait;
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::domain::DomainError;
use crate::interfaces::{TokenClaims, TokenService};

/// JWT implementation of TokenService
pub struct JwtTokenService {
    config: JwtConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtTokenService {
    pub fn new(config: JwtConfig) -> Self {
        let encoding_key = EncodingKey::from_secret(config.secret.as_bytes());
        let decoding_key = DecodingKey::from_secret(config.secret.as_bytes());
        Self {
            config,
            encoding_key,
            decoding_key,
        }
    }
}

#[async_trait]
impl TokenService for JwtTokenService {
    fn generate_token(&self, user_id: Uuid, email: &str) -> Result<String, DomainError> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.config.expiry_hours as i64);

        let claims = TokenClaims {
            sub: user_id,
            email: email.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| DomainError::InternalError(format!("Failed to generate token: {}", e)))
    }

    fn validate_token(&self, token: &str) -> Result<TokenClaims, DomainError> {
        let validation = Validation::default();

        let token_data =
            decode::<TokenClaims>(token, &self.decoding_key, &validation).map_err(|e| {
                match e.kind() {
                    jsonwebtoken::errors::ErrorKind::ExpiredSignature => DomainError::TokenExpired,
                    _ => DomainError::InvalidToken,
                }
            })?;

        Ok(token_data.claims)
    }
}
