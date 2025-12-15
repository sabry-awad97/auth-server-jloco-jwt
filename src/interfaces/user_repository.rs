use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{DomainError, User};

/// Repository abstraction for user persistence operations
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Find a user by their unique ID
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError>;

    /// Find a user by their email address
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;

    /// Create a new user in the repository
    async fn create(&self, user: &User) -> Result<User, DomainError>;

    /// Update an existing user
    async fn update(&self, user: &User) -> Result<User, DomainError>;

    /// Delete a user by their ID
    async fn delete(&self, id: Uuid) -> Result<(), DomainError>;

    /// Check if a user exists with the given email
    async fn exists_by_email(&self, email: &str) -> Result<bool, DomainError>;
}
