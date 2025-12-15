pub use sea_orm_migration::prelude::*;
mod m20251215_000001_users;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251215_000001_users::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
