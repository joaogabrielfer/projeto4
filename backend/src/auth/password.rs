use anyhow::anyhow;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::error::{AppError, AppResult};

pub async fn hash_password(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|err| AppError::Internal(anyhow!("failed to hash password: {err}")))
    })
    .await
    .map_err(|err| AppError::Internal(anyhow!("password hashing task failed: {err}")))?
}

pub async fn verify_password(password: String, password_hash: String) -> AppResult<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&password_hash)
            .map_err(|err| AppError::Internal(anyhow!("invalid stored password hash: {err}")))?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    })
    .await
    .map_err(|err| AppError::Internal(anyhow!("password verification task failed: {err}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_and_verify_roundtrip() {
        let hash = hash_password("super-secret-123".to_string()).await.unwrap();
        assert!(verify_password("super-secret-123".to_string(), hash.clone()).await.unwrap());
        assert!(!verify_password("wrong-password".to_string(), hash).await.unwrap());
    }
}
