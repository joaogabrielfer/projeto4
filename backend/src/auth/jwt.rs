use anyhow::anyhow;
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    iat: usize,
    exp: usize,
}

pub fn encode_jwt(user_id: Uuid, secret: &str, exp_hours: u64) -> AppResult<String> {
    let now = Utc::now().timestamp();
    let exp_secs = i64::try_from(exp_hours)
        .ok()
        .and_then(|h| h.checked_mul(3600))
        .ok_or_else(|| AppError::Internal(anyhow!("JWT_EXP_HOURS overflow")))?;

    let iat = usize::try_from(now)
        .map_err(|_| AppError::Internal(anyhow!("system clock before UNIX epoch")))?;
    let exp = usize::try_from(now + exp_secs)
        .map_err(|_| AppError::Internal(anyhow!("JWT expiration timestamp overflow")))?;

    let claims = Claims {
        sub: user_id,
        iat,
        exp,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|err| AppError::Internal(anyhow!("failed to sign JWT: {err}")))
}

pub fn decode_jwt(token: &str, secret: &str) -> AppResult<Uuid> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::unauthorized("Invalid or expired authentication token."))?;

    Ok(token_data.claims.sub)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET: &str = "test-secret-key-at-least-32-characters-long";

    #[test]
    fn encode_and_decode_roundtrip() {
        let user_id = Uuid::new_v4();
        let token = encode_jwt(user_id, TEST_SECRET, 24).unwrap();
        let decoded = decode_jwt(&token, TEST_SECRET).unwrap();
        assert_eq!(decoded, user_id);
    }

    #[test]
    fn rejects_wrong_secret() {
        let user_id = Uuid::new_v4();
        let token = encode_jwt(user_id, TEST_SECRET, 24).unwrap();
        let err = decode_jwt(&token, "different-secret-key-at-least-32-chars-long");
        assert!(err.is_err());
    }
}
