use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::domain::{DomainError, User};
use crate::interfaces::UserRepository;

// Sea-ORM entity for users table
pub mod users {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "users")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        #[sea_orm(unique)]
        pub email: String,
        pub password_hash: String,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// PostgreSQL implementation of UserRepository using Sea-ORM
pub struct PgUserRepository {
    db: DatabaseConnection,
}

impl PgUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let result = users::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(result.map(|m| {
            User::from_existing(m.id, m.email, m.password_hash, m.created_at, m.updated_at)
        }))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(result.map(|m| {
            User::from_existing(m.id, m.email, m.password_hash, m.created_at, m.updated_at)
        }))
    }

    async fn create(&self, user: &User) -> Result<User, DomainError> {
        let active_model = users::ActiveModel {
            id: Set(user.id),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            created_at: Set(user.created_at),
            updated_at: Set(user.updated_at),
        };

        let result = active_model
            .insert(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(User::from_existing(
            result.id,
            result.email,
            result.password_hash,
            result.created_at,
            result.updated_at,
        ))
    }

    async fn update(&self, user: &User) -> Result<User, DomainError> {
        let active_model = users::ActiveModel {
            id: Set(user.id),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            created_at: Set(user.created_at),
            updated_at: Set(user.updated_at),
        };

        let result = active_model
            .update(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(User::from_existing(
            result.id,
            result.email,
            result.password_hash,
            result.created_at,
            result.updated_at,
        ))
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        users::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn exists_by_email(&self, email: &str) -> Result<bool, DomainError> {
        let result = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(result.is_some())
    }
}
