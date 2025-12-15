use async_trait::async_trait;
use axum::Extension;
use loco_rs::{
    Result,
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{BootResult, StartMode, create_app},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    prelude::{Routes, get, post},
    task::Tasks,
};
use migration::Migrator;
use std::path::Path;

use crate::config::JwtConfig;
use crate::di::AppState;
use crate::web::controllers::auth_controller;

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![])
    }

    fn routes(ctx: &AppContext) -> AppRoutes {
        // Load JWT config from environment
        let jwt_config = JwtConfig::from_env().unwrap_or_default();

        // Create app state with wired dependencies
        let app_state = AppState::new(ctx.db.clone(), jwt_config);

        // Create auth routes using Loco's Routes type with layer applied
        let auth_routes = Routes::new()
            .prefix("/api/auth")
            .add("/register", post(auth_controller::register))
            .add("/login", post(auth_controller::login))
            .add("/me", get(auth_controller::me))
            .add("/refresh", post(auth_controller::refresh))
            .layer(Extension(app_state.auth_service));

        AppRoutes::with_default_routes().add_route(auth_routes)
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
    }

    async fn truncate(_ctx: &AppContext) -> Result<()> {
        Ok(())
    }

    async fn seed(_ctx: &AppContext, _base: &Path) -> Result<()> {
        Ok(())
    }
}
