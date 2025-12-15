use axum::{
    Router,
    routing::{get, post},
};

use crate::web::controllers::auth_controller;

/// Create authentication routes
pub fn auth_routes() -> Router {
    Router::new()
        .route("/register", post(auth_controller::register))
        .route("/login", post(auth_controller::login))
        .route("/me", get(auth_controller::me))
        .route("/refresh", post(auth_controller::refresh))
}
