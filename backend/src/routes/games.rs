use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
};
use uuid::Uuid;

use crate::{
    auth::extractor::AuthOrganizer,
    error::AppResult,
    models::game::{CreateGameRequest, GameResponse, PublicGameResponse, UpdateGameRequest},
    services,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/games", post(create_game))
        .route("/me/games", get(list_my_games))
        .route("/games/{id}", patch(update_game))
        .route("/g/{share_code}", get(get_public_game))
}

async fn create_game(
    State(state): State<AppState>,
    AuthOrganizer(organizer_id): AuthOrganizer,
    Json(req): Json<CreateGameRequest>,
) -> AppResult<(StatusCode, Json<GameResponse>)> {
    let game = services::games::create_game(&state, organizer_id, req).await?;
    Ok((StatusCode::CREATED, Json(game)))
}

async fn list_my_games(
    State(state): State<AppState>,
    AuthOrganizer(organizer_id): AuthOrganizer,
) -> AppResult<Json<Vec<GameResponse>>> {
    let games = services::games::list_my_games(&state, organizer_id).await?;
    Ok(Json(games))
}

async fn update_game(
    State(state): State<AppState>,
    AuthOrganizer(organizer_id): AuthOrganizer,
    Path(game_id): Path<Uuid>,
    Json(req): Json<UpdateGameRequest>,
) -> AppResult<Json<GameResponse>> {
    let game = services::games::update_game(&state, organizer_id, game_id, req).await?;
    Ok(Json(game))
}

async fn get_public_game(
    State(state): State<AppState>,
    Path(share_code): Path<String>,
) -> AppResult<Json<PublicGameResponse>> {
    let game = services::games::get_public_game(&state, &share_code).await?;
    Ok(Json(game))
}
