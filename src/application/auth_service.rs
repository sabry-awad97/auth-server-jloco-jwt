use std::sync::Arc;

use crate::domain::{DomainError, User};
use crate::infrastructure::security::PasswordService;
use crate::interfaces::{TokenClaims, TokenService, UserRepository};

/// Authentication response containing user and token
pub struct AuthResponse {
    pub user: User,
    pub token: String,
}

/// Authentication service - orchestrates auth use cases
pub struct AuthService {
    user_repository: Arc<dyn UserRepository>,
    token_service: Arc<dyn TokenService>,
}

impl AuthService {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        token_service: Arc<dyn TokenService>,
    ) -> Self {
        Self {
            user_repository,
            token_service,
        }
    }

    /// Register a new user
    pub async fn register(
        &self,
        email: String,
        password: String,
    ) -> Result<AuthResponse, DomainError> {
        // Validate password strength
        PasswordService::validate_password_strength(&password)?;

        // Check if user already exists
        if self.user_repository.exists_by_email(&email).await? {
            return Err(DomainError::UserAlreadyExists(email));
        }

        // Hash password
        let password_hash = PasswordService::hash_password(&password)?;

        // Create user
        let user = User::new(email.clone(), password_hash);
        let created_user = self.user_repository.create(&user).await?;

        // Generate token
        let token = self
            .token_service
            .generate_token(created_user.id, &created_user.email)?;

        Ok(AuthResponse {
            user: created_user,
            token,
        })
    }

    /// Login with email and password
    pub async fn login(
        &self,
        email: String,
        password: String,
    ) -> Result<AuthResponse, DomainError> {
        // Find user by email
        let user = self
            .user_repository
            .find_by_email(&email)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;

        // Verify password
        if !PasswordService::verify_password(&password, &user.password_hash)? {
            return Err(DomainError::InvalidCredentials);
        }

        // Generate token
        let token = self.token_service.generate_token(user.id, &user.email)?;

        Ok(AuthResponse { user, token })
    }

    /// Validate a token and return claims
    pub fn validate_token(&self, token: &str) -> Result<TokenClaims, DomainError> {
        self.token_service.validate_token(token)
    }

    /// Get user by ID (for protected routes)
    pub async fn get_user(&self, user_id: uuid::Uuid) -> Result<User, DomainError> {
        self.user_repository
            .find_by_id(user_id)
            .await?
            .ok_or(DomainError::UserNotFound)
    }

    /// Refresh token - issues a new token for an authenticated user
    pub async fn refresh_token(&self, user_id: uuid::Uuid) -> Result<String, DomainError> {
        let user = self.get_user(user_id).await?;
        self.token_service.generate_token(user.id, &user.email)
    }
}
