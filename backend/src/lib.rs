pub mod auth;
pub mod config;
pub mod error;
pub mod models;
pub mod routes;
pub mod services;
pub mod state;

use std::path::PathBuf;

use anyhow::Context;
use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, header},
};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::state::AppState;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

pub fn build_router(state: AppState) -> anyhow::Result<Router> {
    let origins: Vec<HeaderValue> = state
        .config
        .cors_origins
        .iter()
        .map(|origin| {
            origin
                .parse::<HeaderValue>()
                .with_context(|| format!("invalid CORS origin: {origin}"))
        })
        .collect::<anyhow::Result<_>>()?;

    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            HeaderName::from_static("x-guest-token"),
        ]);

    let static_dir = state.config.static_dir.clone();

    let mut router = Router::new()
        .nest("/api", routes::api_router())
        .with_state(state);

    if let Some(dir) = static_dir {
        let index_path = PathBuf::from(&dir).join("index.html");
        tracing::info!(static_dir = %dir, "serving static frontend assets");
        let spa_service = ServeDir::new(&dir).fallback(ServeFile::new(index_path));
        router = router.fallback_service(spa_service);
    }

    let router = router.layer(cors).layer(TraceLayer::new_for_http());

    Ok(router)
}
