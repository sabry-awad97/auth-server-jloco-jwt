use serde::Deserialize;

/// JWT configuration loaded from environment
#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    /// Secret key for signing tokens
    pub secret: String,
    /// Token expiry in hours
    pub expiry_hours: u32,
    /// Optional issuer claim
    pub issuer: Option<String>,
}

impl JwtConfig {
    /// Load JWT configuration from environment variables
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            secret: std::env::var("JWT_SECRET")?,
            expiry_hours: std::env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            issuer: std::env::var("JWT_ISSUER").ok(),
        })
    }
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: "default-secret-change-in-production".to_string(),
            expiry_hours: 24,
            issuer: None,
        }
    }
}
