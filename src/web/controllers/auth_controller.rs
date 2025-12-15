use axum::{Extension, Json, http::StatusCode};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::AuthService;
use crate::domain::DomainError;
use crate::web::middleware::JwtGuard;

/// Request payload for registration
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

/// Request payload for login
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Response for authentication endpoints
#[derive(Debug, Serialize)]
pub struct AuthResponseDto {
    pub id: Uuid,
    pub email: String,
    pub token: String,
}

/// Response for user profile
#[derive(Debug, Serialize)]
pub struct UserResponseDto {
    pub id: Uuid,
    pub email: String,
}

/// Response containing just a token
#[derive(Debug, Serialize)]
pub struct TokenResponseDto {
    pub token: String,
}

/// Error response type alias for cleaner signatures
pub type ApiError = (StatusCode, Json<ApiErrorResponse>);

/// Error response body
#[derive(Debug, Serialize)]
pub struct ApiErrorResponse {
    pub error: String,
    pub code: u16,
}

/// Convert DomainError to API error tuple
fn to_api_error(err: DomainError) -> ApiError {
    let status_code = err.status_code();
    let message = if err.is_client_error() {
        err.to_string()
    } else {
        "Internal server error".to_string()
    };

    (
        StatusCode::from_u16(status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(ApiErrorResponse {
            error: message,
            code: status_code,
        }),
    )
}

/// POST /api/auth/register
pub async fn register(
    Extension(auth_service): Extension<std::sync::Arc<AuthService>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let response = auth_service
        .register(payload.email, payload.password)
        .await
        .map_err(to_api_error)?;

    Ok(Json(AuthResponseDto {
        id: response.user.id,
        email: response.user.email,
        token: response.token,
    }))
}

/// POST /api/auth/login
pub async fn login(
    Extension(auth_service): Extension<std::sync::Arc<AuthService>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let response = auth_service
        .login(payload.email, payload.password)
        .await
        .map_err(to_api_error)?;

    Ok(Json(AuthResponseDto {
        id: response.user.id,
        email: response.user.email,
        token: response.token,
    }))
}

/// GET /api/auth/me (protected)
pub async fn me(
    Extension(auth_service): Extension<std::sync::Arc<AuthService>>,
    jwt_guard: JwtGuard,
) -> Result<Json<UserResponseDto>, ApiError> {
    let user = auth_service
        .get_user(jwt_guard.claims.sub)
        .await
        .map_err(to_api_error)?;

    Ok(Json(UserResponseDto {
        id: user.id,
        email: user.email,
    }))
}

/// POST /api/auth/refresh (protected)
pub async fn refresh(
    Extension(auth_service): Extension<std::sync::Arc<AuthService>>,
    jwt_guard: JwtGuard,
) -> Result<Json<TokenResponseDto>, ApiError> {
    let token = auth_service
        .refresh_token(jwt_guard.claims.sub)
        .await
        .map_err(to_api_error)?;

    Ok(Json(TokenResponseDto { token }))
}
