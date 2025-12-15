use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::application::AuthService;
use crate::config::JwtConfig;
use crate::infrastructure::persistence::PgUserRepository;
use crate::infrastructure::security::JwtTokenService;
use crate::interfaces::{TokenService, UserRepository};

/// Application state container - holds all wired dependencies
#[derive(Clone)]
pub struct AppState {
    pub auth_service: Arc<AuthService>,
}

impl AppState {
    /// Create a new AppState with all dependencies wired
    pub fn new(db: DatabaseConnection, jwt_config: JwtConfig) -> Self {
        // Create infrastructure implementations
        let user_repository: Arc<dyn UserRepository> = Arc::new(PgUserRepository::new(db));
        let token_service: Arc<dyn TokenService> = Arc::new(JwtTokenService::new(jwt_config));

        // Create application services
        let auth_service = Arc::new(AuthService::new(user_repository, token_service));

        Self { auth_service }
    }
}
