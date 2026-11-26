use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use uuid::Uuid;

use crate::{
    auth::{
        extractor::AuthOrganizer,
        guest_token::{GuestToken, OptionalGuestToken},
    },
    error::AppResult,
    models::participant::{
        CancelParticipationResponse, JoinGameRequest, JoinGameResponse,
        OrganizerParticipantsResponse, ParticipantResponse,
    },
    services,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/g/{share_code}/participants", post(join_game))
        .route("/g/{share_code}/participants/me", get(get_my_participation))
        .route(
            "/g/{share_code}/participants/me/cancel",
            post(cancel_my_participation),
        )
        .route(
            "/g/{share_code}/participants/me/mock-payment",
            post(mock_payment),
        )
        .route(
            "/games/{id}/participants",
            get(list_game_participants),
        )
}

async fn join_game(
    State(state): State<AppState>,
    Path(share_code): Path<String>,
    OptionalGuestToken(existing_token): OptionalGuestToken,
    Json(req): Json<JoinGameRequest>,
) -> AppResult<(StatusCode, Json<JoinGameResponse>)> {
    let (response, created) =
        services::participants::join_game(&state, &share_code, existing_token, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(response)))
}

async fn get_my_participation(
    State(state): State<AppState>,
    Path(share_code): Path<String>,
    GuestToken(raw_token): GuestToken,
) -> AppResult<Json<ParticipantResponse>> {
    let participant =
        services::participants::get_my_participation(&state, &share_code, &raw_token).await?;
    Ok(Json(participant))
}

async fn cancel_my_participation(
    State(state): State<AppState>,
    Path(share_code): Path<String>,
    GuestToken(raw_token): GuestToken,
) -> AppResult<Json<CancelParticipationResponse>> {
    let response =
        services::participants::cancel_my_participation(&state, &share_code, &raw_token).await?;
    Ok(Json(response))
}

async fn mock_payment(
    State(state): State<AppState>,
    Path(share_code): Path<String>,
    GuestToken(raw_token): GuestToken,
) -> AppResult<Json<ParticipantResponse>> {
    let participant = services::participants::mock_payment(&state, &share_code, &raw_token).await?;
    Ok(Json(participant))
}

async fn list_game_participants(
    State(state): State<AppState>,
    AuthOrganizer(organizer_id): AuthOrganizer,
    Path(game_id): Path<Uuid>,
) -> AppResult<Json<OrganizerParticipantsResponse>> {
    let response =
        services::participants::list_game_participants(&state, organizer_id, game_id).await?;
    Ok(Json(response))
}
