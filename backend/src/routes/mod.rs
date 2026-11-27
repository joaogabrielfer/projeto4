pub mod auth;
pub mod games;
pub mod health;
pub mod participants;

use axum::{Router, routing::get};

use crate::{error::AppError, state::AppState};

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .nest("/auth", auth::router())
        .merge(games::router())
        .merge(participants::router())
        .fallback(api_not_found)
}

async fn api_not_found() -> AppError {
    AppError::not_found("API endpoint not found.")
}
