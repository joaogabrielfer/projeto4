use axum::{extract::FromRequestParts, http::request::Parts};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

use crate::{error::AppError, state::AppState};

pub const GUEST_TOKEN_HEADER: &str = "x-guest-token";

/// Generates a 256-bit cryptographically random URL-safe guest token
/// alongside its hex-encoded SHA-256 hash for database storage.
pub fn generate_guest_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes);

    let raw_token = URL_SAFE_NO_PAD.encode(bytes);
    let token_hash = hash_guest_token(&raw_token);
    (raw_token, token_hash)
}

pub fn hash_guest_token(raw_token: &str) -> String {
    let digest = Sha256::digest(raw_token.as_bytes());
    hex::encode(digest)
}

#[derive(Debug, Clone)]
pub struct GuestToken(pub String);

impl FromRequestParts<AppState> for GuestToken {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_header_token(parts)
            .ok_or_else(|| AppError::unauthorized("Missing or empty X-Guest-Token header."))?;
        Ok(Self(token))
    }
}

#[derive(Debug, Clone)]
pub struct OptionalGuestToken(pub Option<String>);

impl FromRequestParts<AppState> for OptionalGuestToken {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self(extract_header_token(parts)))
    }
}

fn extract_header_token(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(GUEST_TOKEN_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_unique_tokens_and_deterministic_hashes() {
        let (raw1, hash1) = generate_guest_token();
        let (raw2, hash2) = generate_guest_token();

        assert_eq!(raw1.len(), 43);
        assert_eq!(hash1.len(), 64);
        assert_ne!(raw1, raw2);
        assert_ne!(hash1, hash2);
        assert_eq!(hash_guest_token(&raw1), hash1);
    }
}
