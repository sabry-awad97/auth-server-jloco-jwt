use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use std::sync::Arc;

use crate::application::AuthService;
use crate::interfaces::TokenClaims;

/// JWT guard middleware - extracts and validates JWT from Authorization header
pub struct JwtGuard {
    pub claims: TokenClaims,
}

impl<S> FromRequestParts<S> for JwtGuard
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Get auth service from extensions
        let auth_service = parts.extensions.get::<Arc<AuthService>>().ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "Auth service not configured",
        ))?;

        // Extract Authorization header
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|value| value.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header"))?;

        // Check Bearer prefix and extract token
        let token = auth_header.strip_prefix("Bearer ").ok_or((
            StatusCode::UNAUTHORIZED,
            "Invalid Authorization header format",
        ))?;

        // Validate token
        let claims = auth_service
            .validate_token(token)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token"))?;

        Ok(JwtGuard { claims })
    }
}
