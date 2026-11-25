use anyhow::anyhow;
use rand::RngExt;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::game::{
        CreateGameRequest, GameCounts, GameResponse, GameRow, GameStatus, GameWithCountsRow,
        PublicGameResponse, PublicParticipantResponse, UpdateGameRequest,
    },
    state::AppState,
};

const PG_UNIQUE_VIOLATION: &str = "23505";
const SHARE_CODE_ALPHABET: &[u8] = b"23456789abcdefghjkmnpqrstuvwxyz";
const SHARE_CODE_LEN: usize = 8;
const MAX_SHARE_CODE_RETRIES: usize = 5;

pub async fn create_game(
    state: &AppState,
    organizer_id: Uuid,
    req: CreateGameRequest,
) -> AppResult<GameResponse> {
    let name = validate_required_text("name", &req.name, 120)?;
    let description = normalize_optional_text("description", req.description, 1000)?;
    let sport = validate_required_text("sport", &req.sport, 60)?;
    let format = validate_required_text("format", &req.format, 60)?;
    let location_name = validate_required_text("location_name", &req.location_name, 120)?;
    let location_address = normalize_optional_text("location_address", req.location_address, 250)?;

    if req.max_players <= 0 {
        return Err(AppError::validation(
            "max_players must be greater than zero.",
        ));
    }
    if req.price_cents < 0 {
        return Err(AppError::validation("price_cents must be zero or greater."));
    }

    for _ in 0..MAX_SHARE_CODE_RETRIES {
        let share_code = generate_share_code();

        let result = sqlx::query_as::<_, GameRow>(
            r#"
            INSERT INTO games (
                organizer_id,
                name,
                description,
                sport,
                format,
                starts_at,
                location_name,
                location_address,
                max_players,
                price_cents,
                share_code
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING
                id, organizer_id, name, description, sport, format,
                starts_at, location_name, location_address, max_players,
                price_cents, status, share_code, created_at
            "#,
        )
        .bind(organizer_id)
        .bind(&name)
        .bind(&description)
        .bind(&sport)
        .bind(&format)
        .bind(req.starts_at)
        .bind(&location_name)
        .bind(&location_address)
        .bind(req.max_players)
        .bind(req.price_cents)
        .bind(&share_code)
        .fetch_one(&state.db)
        .await;

        match result {
            Ok(row) => {
                return Ok(GameResponse::from_row_and_counts(row, GameCounts::default()));
            }
            Err(err) if is_unique_violation(&err) => continue,
            Err(err) => return Err(AppError::Database(err)),
        }
    }

    Err(AppError::Internal(anyhow!(
        "failed to generate a unique share_code after {MAX_SHARE_CODE_RETRIES} attempts"
    )))
}

pub async fn list_my_games(state: &AppState, organizer_id: Uuid) -> AppResult<Vec<GameResponse>> {
    let rows = sqlx::query_as::<_, GameWithCountsRow>(
        r#"
        SELECT
            g.id,
            g.organizer_id,
            g.name,
            g.description,
            g.sport,
            g.format,
            g.starts_at,
            g.location_name,
            g.location_address,
            g.max_players,
            g.price_cents,
            g.status,
            g.share_code,
            g.created_at,
            COUNT(gp.id) FILTER (WHERE gp.status = 'confirmed') AS confirmed_count,
            COUNT(gp.id) FILTER (WHERE gp.status = 'waiting') AS waiting_count,
            COUNT(gp.id) FILTER (WHERE gp.status = 'confirmed' AND gp.payment_status = 'paid') AS paid_count
        FROM games g
        LEFT JOIN game_participants gp ON gp.game_id = g.id
        WHERE g.organizer_id = $1
        GROUP BY g.id
        ORDER BY g.starts_at DESC, g.created_at DESC
        "#,
    )
    .bind(organizer_id)
    .fetch_all(&state.db)
    .await?;

    Ok(rows.into_iter().map(GameResponse::from).collect())
}

pub async fn get_public_game(state: &AppState, share_code: &str) -> AppResult<PublicGameResponse> {
    let share_code = share_code.trim();
    if share_code.is_empty() {
        return Err(AppError::not_found("Game not found."));
    }

    let game = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, organizer_id, name, description, sport, format,
            starts_at, location_name, location_address, max_players,
            price_cents, status, share_code, created_at
        FROM games
        WHERE share_code = $1
        "#,
    )
    .bind(share_code)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    let participants = sqlx::query_as::<_, PublicParticipantResponse>(
        r#"
        SELECT id, guest_name, status, payment_status, joined_at
        FROM game_participants
        WHERE game_id = $1 AND status IN ('confirmed', 'waiting')
        ORDER BY joined_at ASC, id ASC
        "#,
    )
    .bind(game.id)
    .fetch_all(&state.db)
    .await?;

    let mut confirmed = Vec::new();
    let mut waiting = Vec::new();
    let mut paid_count: i64 = 0;

    for participant in participants {
        if participant.status == "confirmed" {
            if participant.payment_status == "paid" {
                paid_count += 1;
            }
            confirmed.push(participant);
        } else {
            waiting.push(participant);
        }
    }

    let counts = GameCounts {
        confirmed_count: confirmed.len() as i64,
        waiting_count: waiting.len() as i64,
        paid_count,
    };

    Ok(PublicGameResponse {
        game: GameResponse::from_row_and_counts(game, counts),
        confirmed,
        waiting,
    })
}

pub async fn update_game(
    state: &AppState,
    organizer_id: Uuid,
    game_id: Uuid,
    req: UpdateGameRequest,
) -> AppResult<GameResponse> {
    let mut tx = state.db.begin().await?;

    let existing = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, organizer_id, name, description, sport, format,
            starts_at, location_name, location_address, max_players,
            price_cents, status, share_code, created_at
        FROM games
        WHERE id = $1
        FOR UPDATE
        "#,
    )
    .bind(game_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    if existing.organizer_id != organizer_id {
        return Err(AppError::forbidden(
            "You do not have permission to modify this game.",
        ));
    }

    if existing.status != GameStatus::Open.as_str() {
        return Err(AppError::conflict(
            "GAME_CLOSED",
            "Cancelled or finished games cannot be edited.",
        ));
    }

    let name = match req.name {
        Some(v) => validate_required_text("name", &v, 120)?,
        None => existing.name,
    };
    let description = match req.description {
        Some(v) => normalize_optional_text("description", v, 1000)?,
        None => existing.description,
    };
    let sport = match req.sport {
        Some(v) => validate_required_text("sport", &v, 60)?,
        None => existing.sport,
    };
    let format = match req.format {
        Some(v) => validate_required_text("format", &v, 60)?,
        None => existing.format,
    };
    let starts_at = req.starts_at.unwrap_or(existing.starts_at);
    let location_name = match req.location_name {
        Some(v) => validate_required_text("location_name", &v, 120)?,
        None => existing.location_name,
    };
    let location_address = match req.location_address {
        Some(v) => normalize_optional_text("location_address", v, 250)?,
        None => existing.location_address,
    };
    let max_players = req.max_players.unwrap_or(existing.max_players);
    let price_cents = req.price_cents.unwrap_or(existing.price_cents);
    let status = req
        .status
        .map(GameStatus::as_str)
        .unwrap_or(existing.status.as_str());

    if max_players <= 0 {
        return Err(AppError::validation(
            "max_players must be greater than zero.",
        ));
    }
    if price_cents < 0 {
        return Err(AppError::validation("price_cents must be zero or greater."));
    }

    let confirmed_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM game_participants
        WHERE game_id = $1 AND status = 'confirmed'
        "#,
    )
    .bind(game_id)
    .fetch_one(&mut *tx)
    .await?;

    if i64::from(max_players) < confirmed_count {
        return Err(AppError::conflict(
            "CAPACITY_BELOW_CONFIRMED",
            format!(
                "Cannot set max_players to {max_players} when {confirmed_count} participants are already confirmed."
            ),
        ));
    }

    let updated = sqlx::query_as::<_, GameRow>(
        r#"
        UPDATE games
        SET
            name = $2,
            description = $3,
            sport = $4,
            format = $5,
            starts_at = $6,
            location_name = $7,
            location_address = $8,
            max_players = $9,
            price_cents = $10,
            status = $11
        WHERE id = $1
        RETURNING
            id, organizer_id, name, description, sport, format,
            starts_at, location_name, location_address, max_players,
            price_cents, status, share_code, created_at
        "#,
    )
    .bind(game_id)
    .bind(&name)
    .bind(&description)
    .bind(&sport)
    .bind(&format)
    .bind(starts_at)
    .bind(&location_name)
    .bind(&location_address)
    .bind(max_players)
    .bind(price_cents)
    .bind(status)
    .fetch_one(&mut *tx)
    .await?;

    // If the game remains open and capacity now exceeds confirmed participants,
    // automatically promote waitlisted players in FIFO order (joined_at, id).
    if updated.status == GameStatus::Open.as_str() {
        let spots_to_fill = i64::from(updated.max_players) - confirmed_count;
        if spots_to_fill > 0 {
            sqlx::query(
                r#"
                UPDATE game_participants
                SET status = 'confirmed', updated_at = now()
                WHERE id IN (
                    SELECT id
                    FROM game_participants
                    WHERE game_id = $1 AND status = 'waiting'
                    ORDER BY joined_at ASC, id ASC
                    LIMIT $2
                )
                "#,
            )
            .bind(game_id)
            .bind(spots_to_fill)
            .execute(&mut *tx)
            .await?;
        }
    }

    let counts = sqlx::query_as::<_, GameCounts>(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE status = 'confirmed') AS confirmed_count,
            COUNT(*) FILTER (WHERE status = 'waiting') AS waiting_count,
            COUNT(*) FILTER (WHERE status = 'confirmed' AND payment_status = 'paid') AS paid_count
        FROM game_participants
        WHERE game_id = $1
        "#,
    )
    .bind(game_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(GameResponse::from_row_and_counts(updated, counts))
}

fn generate_share_code() -> String {
    let mut rng = rand::rng();
    (0..SHARE_CODE_LEN)
        .map(|_| {
            let idx = rng.random_range(0..SHARE_CODE_ALPHABET.len());
            SHARE_CODE_ALPHABET[idx] as char
        })
        .collect()
}

fn validate_required_text(field: &str, raw: &str, max_len: usize) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation(format!("{field} must not be empty.")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::validation(format!(
            "{field} must be at most {max_len} characters."
        )));
    }
    Ok(trimmed.to_string())
}

fn normalize_optional_text(
    field: &str,
    raw: Option<String>,
    max_len: usize,
) -> AppResult<Option<String>> {
    match raw {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max_len {
                return Err(AppError::validation(format!(
                    "{field} must be at most {max_len} characters."
                )));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some(PG_UNIQUE_VIOLATION)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_code_has_expected_length_and_charset() {
        let code = generate_share_code();
        assert_eq!(code.len(), SHARE_CODE_LEN);
        assert!(code.bytes().all(|b| SHARE_CODE_ALPHABET.contains(&b)));
    }
}
