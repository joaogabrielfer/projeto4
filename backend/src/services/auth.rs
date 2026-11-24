use uuid::Uuid;

use crate::{
    auth::{
        jwt::encode_jwt,
        password::{hash_password, verify_password},
    },
    error::{AppError, AppResult},
    models::user::{AuthResponse, LoginRequest, RegisterRequest, UserResponse, UserRow},
    state::AppState,
};

const PG_UNIQUE_VIOLATION: &str = "23505";

pub async fn register(state: &AppState, req: RegisterRequest) -> AppResult<AuthResponse> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("Name must not be empty."));
    }
    if name.chars().count() > 100 {
        return Err(AppError::validation("Name must be at most 100 characters."));
    }

    let email = normalize_and_validate_email(&req.email)?;

    if req.password.len() < 8 {
        return Err(AppError::validation(
            "Password must be at least 8 characters long.",
        ));
    }
    if req.password.len() > 128 {
        return Err(AppError::validation(
            "Password must be at most 128 characters long.",
        ));
    }

    let password_hash = hash_password(req.password).await?;

    let user = sqlx::query_as::<_, UserRow>(
        r#"
        INSERT INTO users (name, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, name, email, password_hash, created_at
        "#,
    )
    .bind(name)
    .bind(&email)
    .bind(&password_hash)
    .fetch_one(&state.db)
    .await
    .map_err(|err| {
        if is_unique_violation(&err) {
            AppError::conflict("EMAIL_TAKEN", "An account with this email already exists.")
        } else {
            AppError::Database(err)
        }
    })?;

    let token = encode_jwt(user.id, &state.config.jwt_secret, state.config.jwt_exp_hours)?;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<AuthResponse> {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return Err(AppError::unauthorized("Invalid email or password."));
    }

    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, name, email, password_hash, created_at
        FROM users
        WHERE email = $1
        "#,
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

    let Some(user) = user else {
        return Err(AppError::unauthorized("Invalid email or password."));
    };

    let valid = verify_password(req.password, user.password_hash.clone()).await?;
    if !valid {
        return Err(AppError::unauthorized("Invalid email or password."));
    }

    let token = encode_jwt(user.id, &state.config.jwt_secret, state.config.jwt_exp_hours)?;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}

pub async fn me(state: &AppState, user_id: Uuid) -> AppResult<UserResponse> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, name, email, password_hash, created_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::unauthorized("Authenticated user no longer exists."))?;

    Ok(user.into())
}

fn normalize_and_validate_email(raw: &str) -> AppResult<String> {
    let email = raw.trim().to_lowercase();
    let Some((local, domain)) = email.split_once('@') else {
        return Err(AppError::validation("Email must be a valid email address."));
    };

    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || email.chars().any(char::is_whitespace)
    {
        return Err(AppError::validation("Email must be a valid email address."));
    }

    Ok(email)
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some(PG_UNIQUE_VIOLATION)
    )
}
