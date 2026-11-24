use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};

use crate::{
    auth::extractor::AuthOrganizer,
    error::AppResult,
    models::user::{AuthResponse, LoginRequest, RegisterRequest, UserResponse},
    services,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthResponse>)> {
    let response = services::auth::register(&state, req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let response = services::auth::login(&state, req).await?;
    Ok(Json(response))
}

async fn me(
    State(state): State<AppState>,
    AuthOrganizer(user_id): AuthOrganizer,
) -> AppResult<Json<UserResponse>> {
    let user = services::auth::me(&state, user_id).await?;
    Ok(Json(user))
}
