use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use uuid::Uuid;

use crate::{auth::jwt::decode_jwt, error::AppError, state::AppState};

#[derive(Debug, Clone, Copy)]
pub struct AuthOrganizer(pub Uuid);

impl FromRequestParts<AppState> for AuthOrganizer {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::unauthorized("Missing Authorization header."))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                AppError::unauthorized("Authorization header must use Bearer <token> format.")
            })?;

        let user_id = decode_jwt(token, &state.config.jwt_secret)?;
        Ok(Self(user_id))
    }
}
