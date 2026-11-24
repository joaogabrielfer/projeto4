use axum::{Json, extract::State};
use serde::Serialize;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

#[derive(Serialize)]
pub struct HealthResponse {
    status: HealthStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum HealthStatus {
    Ok,
}

pub async fn health(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "database healthcheck failed");
            AppError::ServiceUnavailable("Database is unreachable.".to_string())
        })?;

    Ok(Json(HealthResponse {
        status: HealthStatus::Ok,
    }))
}
