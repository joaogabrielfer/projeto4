pub mod auth;
pub mod health;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .nest("/auth", auth::router())
}
