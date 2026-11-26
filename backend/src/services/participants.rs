use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::guest_token::{generate_guest_token, hash_guest_token},
    error::{AppError, AppResult},
    models::{
        game::{GameCounts, GameResponse, GameRow, GameStatus},
        participant::{
            CancelParticipationResponse, JoinGameRequest, JoinGameResponse,
            OrganizerParticipantsResponse, ParticipantResponse, ParticipantRow, ParticipantStatus,
            PaymentStatus,
        },
    },
    state::AppState,
};

#[derive(sqlx::FromRow)]
struct LockedGame {
    id: Uuid,
    max_players: i32,
    status: String,
}

/// Joins a game as a guest, or idempotently recovers an existing active registration
/// when a valid `X-Guest-Token` for this game is supplied.
///
/// Returns `(JoinGameResponse, created)` where `created` is `true` for a new row (HTTP 201)
/// and `false` when recovering an existing active registration (HTTP 200).
pub async fn join_game(
    state: &AppState,
    share_code: &str,
    existing_token: Option<String>,
    req: JoinGameRequest,
) -> AppResult<(JoinGameResponse, bool)> {
    let share_code = share_code.trim();
    if share_code.is_empty() {
        return Err(AppError::not_found("Game not found."));
    }

    let mut tx = state.db.begin().await?;

    let game = sqlx::query_as::<_, LockedGame>(
        r#"
        SELECT id, max_players, status
        FROM games
        WHERE share_code = $1
        FOR UPDATE
        "#,
    )
    .bind(share_code)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    if game.status != GameStatus::Open.as_str() {
        return Err(AppError::conflict(
            "GAME_CLOSED",
            "This game is no longer accepting participants.",
        ));
    }

    // Idempotent recovery: if caller presents an active token for this game, return it.
    if let Some(raw_token) = existing_token {
        let token_hash = hash_guest_token(&raw_token);
        let existing = sqlx::query_as::<_, ParticipantRow>(
            r#"
            SELECT id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
            FROM game_participants
            WHERE game_id = $1
              AND guest_token_hash = $2
              AND status IN ('confirmed', 'waiting')
            "#,
        )
        .bind(game.id)
        .bind(&token_hash)
        .fetch_optional(&mut *tx)
        .await?;

        if let Some(row) = existing {
            let waitlist_position = compute_waitlist_position_tx(&mut tx, &row).await?;
            tx.commit().await?;
            return Ok((
                JoinGameResponse {
                    participant: ParticipantResponse::from_row(row, waitlist_position),
                    guest_token: None,
                    recovered: true,
                },
                false,
            ));
        }
    }

    let guest_name = req.guest_name.trim();
    if guest_name.is_empty() {
        return Err(AppError::validation("guest_name must not be empty."));
    }
    if guest_name.chars().count() > 80 {
        return Err(AppError::validation(
            "guest_name must be at most 80 characters.",
        ));
    }

    let confirmed_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM game_participants
        WHERE game_id = $1 AND status = 'confirmed'
        "#,
    )
    .bind(game.id)
    .fetch_one(&mut *tx)
    .await?;

    let status = if confirmed_count < i64::from(game.max_players) {
        ParticipantStatus::Confirmed.as_str()
    } else {
        ParticipantStatus::Waiting.as_str()
    };

    let (raw_token, token_hash) = generate_guest_token();

    let inserted = sqlx::query_as::<_, ParticipantRow>(
        r#"
        INSERT INTO game_participants (game_id, guest_name, guest_token_hash, status)
        VALUES ($1, $2, $3, $4)
        RETURNING id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        "#,
    )
    .bind(game.id)
    .bind(guest_name)
    .bind(&token_hash)
    .bind(status)
    .fetch_one(&mut *tx)
    .await?;

    let waitlist_position = compute_waitlist_position_tx(&mut tx, &inserted).await?;
    tx.commit().await?;

    Ok((
        JoinGameResponse {
            participant: ParticipantResponse::from_row(inserted, waitlist_position),
            guest_token: Some(raw_token),
            recovered: false,
        },
        true,
    ))
}

pub async fn get_my_participation(
    state: &AppState,
    share_code: &str,
    raw_token: &str,
) -> AppResult<ParticipantResponse> {
    let share_code = share_code.trim();
    if share_code.is_empty() {
        return Err(AppError::not_found("Game not found."));
    }

    let game_id: Uuid = sqlx::query_scalar("SELECT id FROM games WHERE share_code = $1")
        .bind(share_code)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::not_found("Game not found."))?;

    let token_hash = hash_guest_token(raw_token);
    let row = sqlx::query_as::<_, ParticipantRow>(
        r#"
        SELECT id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        FROM game_participants
        WHERE game_id = $1 AND guest_token_hash = $2
        "#,
    )
    .bind(game_id)
    .bind(&token_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid guest token for this game."))?;

    let waitlist_position = if row.status == ParticipantStatus::Waiting.as_str() {
        Some(fetch_waitlist_position_pool(&state.db, row.game_id, row.joined_at, row.id).await?)
    } else {
        None
    };

    Ok(ParticipantResponse::from_row(row, waitlist_position))
}

pub async fn cancel_my_participation(
    state: &AppState,
    share_code: &str,
    raw_token: &str,
) -> AppResult<CancelParticipationResponse> {
    let share_code = share_code.trim();
    if share_code.is_empty() {
        return Err(AppError::not_found("Game not found."));
    }

    let mut tx = state.db.begin().await?;

    let game = sqlx::query_as::<_, LockedGame>(
        r#"
        SELECT id, max_players, status
        FROM games
        WHERE share_code = $1
        FOR UPDATE
        "#,
    )
    .bind(share_code)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    if game.status != GameStatus::Open.as_str() {
        return Err(AppError::conflict(
            "GAME_CLOSED",
            "Cannot cancel participation on a cancelled or finished game.",
        ));
    }

    let token_hash = hash_guest_token(raw_token);
    let existing = sqlx::query_as::<_, ParticipantRow>(
        r#"
        SELECT id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        FROM game_participants
        WHERE game_id = $1 AND guest_token_hash = $2
        "#,
    )
    .bind(game.id)
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid guest token for this game."))?;

    if existing.status == ParticipantStatus::Cancelled.as_str() {
        return Err(AppError::conflict(
            "ALREADY_CANCELLED",
            "Your participation is already cancelled.",
        ));
    }

    let was_confirmed = existing.status == ParticipantStatus::Confirmed.as_str();

    let cancelled = sqlx::query_as::<_, ParticipantRow>(
        r#"
        UPDATE game_participants
        SET status = 'cancelled', updated_at = now()
        WHERE id = $1
        RETURNING id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        "#,
    )
    .bind(existing.id)
    .fetch_one(&mut *tx)
    .await?;

    let promoted_participant_id = if was_confirmed {
        let next_waiting: Option<Uuid> = sqlx::query_scalar(
            r#"
            SELECT id
            FROM game_participants
            WHERE game_id = $1 AND status = 'waiting'
            ORDER BY joined_at ASC, id ASC
            LIMIT 1
            "#,
        )
        .bind(game.id)
        .fetch_optional(&mut *tx)
        .await?;

        if let Some(promoted_id) = next_waiting {
            sqlx::query(
                r#"
                UPDATE game_participants
                SET status = 'confirmed', updated_at = now()
                WHERE id = $1
                "#,
            )
            .bind(promoted_id)
            .execute(&mut *tx)
            .await?;
            Some(promoted_id)
        } else {
            None
        }
    } else {
        None
    };

    tx.commit().await?;

    Ok(CancelParticipationResponse {
        participant: ParticipantResponse::from_row(cancelled, None),
        promoted_participant_id,
    })
}

pub async fn mock_payment(
    state: &AppState,
    share_code: &str,
    raw_token: &str,
) -> AppResult<ParticipantResponse> {
    let share_code = share_code.trim();
    if share_code.is_empty() {
        return Err(AppError::not_found("Game not found."));
    }

    let mut tx = state.db.begin().await?;

    let game = sqlx::query_as::<_, LockedGame>(
        r#"
        SELECT id, max_players, status
        FROM games
        WHERE share_code = $1
        FOR UPDATE
        "#,
    )
    .bind(share_code)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    if game.status != GameStatus::Open.as_str() {
        return Err(AppError::conflict(
            "GAME_CLOSED",
            "Cannot simulate payment on a cancelled or finished game.",
        ));
    }

    let token_hash = hash_guest_token(raw_token);
    let existing = sqlx::query_as::<_, ParticipantRow>(
        r#"
        SELECT id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        FROM game_participants
        WHERE game_id = $1 AND guest_token_hash = $2
        "#,
    )
    .bind(game.id)
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid guest token for this game."))?;

    if existing.status != ParticipantStatus::Confirmed.as_str() {
        return Err(AppError::conflict(
            "NOT_CONFIRMED",
            "Only confirmed participants can simulate payment.",
        ));
    }

    let updated = if existing.payment_status == PaymentStatus::Paid.as_str() {
        existing
    } else {
        sqlx::query_as::<_, ParticipantRow>(
            r#"
            UPDATE game_participants
            SET payment_status = 'paid', updated_at = now()
            WHERE id = $1
            RETURNING id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
            "#,
        )
        .bind(existing.id)
        .fetch_one(&mut *tx)
        .await?
    };

    tx.commit().await?;

    Ok(ParticipantResponse::from_row(updated, None))
}

pub async fn list_game_participants(
    state: &AppState,
    organizer_id: Uuid,
    game_id: Uuid,
) -> AppResult<OrganizerParticipantsResponse> {
    let game = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, organizer_id, name, description, sport, format,
            starts_at, location_name, location_address, max_players,
            price_cents, status, share_code, created_at
        FROM games
        WHERE id = $1
        "#,
    )
    .bind(game_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("Game not found."))?;

    if game.organizer_id != organizer_id {
        return Err(AppError::forbidden(
            "You do not have permission to view participants for this game.",
        ));
    }

    let rows = sqlx::query_as::<_, ParticipantRow>(
        r#"
        SELECT id, game_id, guest_name, guest_token_hash, status, payment_status, joined_at, updated_at
        FROM game_participants
        WHERE game_id = $1
        ORDER BY joined_at ASC, id ASC
        "#,
    )
    .bind(game.id)
    .fetch_all(&state.db)
    .await?;

    let mut confirmed = Vec::new();
    let mut waiting = Vec::new();
    let mut cancelled = Vec::new();
    let mut paid_count: i64 = 0;

    for row in rows {
        match row.status.as_str() {
            "confirmed" => {
                if row.payment_status == PaymentStatus::Paid.as_str() {
                    paid_count += 1;
                }
                confirmed.push(ParticipantResponse::from_row(row, None));
            }
            "waiting" => {
                let pos = (waiting.len() as i64) + 1;
                waiting.push(ParticipantResponse::from_row(row, Some(pos)));
            }
            _ => {
                cancelled.push(ParticipantResponse::from_row(row, None));
            }
        }
    }

    let counts = GameCounts {
        confirmed_count: confirmed.len() as i64,
        waiting_count: waiting.len() as i64,
        paid_count,
    };

    Ok(OrganizerParticipantsResponse {
        game: GameResponse::from_row_and_counts(game, counts),
        confirmed,
        waiting,
        cancelled,
    })
}

async fn compute_waitlist_position_tx(
    tx: &mut Transaction<'_, Postgres>,
    row: &ParticipantRow,
) -> AppResult<Option<i64>> {
    if row.status != ParticipantStatus::Waiting.as_str() {
        return Ok(None);
    }

    let pos: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM game_participants
        WHERE game_id = $1
          AND status = 'waiting'
          AND (joined_at < $2 OR (joined_at = $2 AND id <= $3))
        "#,
    )
    .bind(row.game_id)
    .bind(row.joined_at)
    .bind(row.id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(Some(pos))
}

async fn fetch_waitlist_position_pool(
    pool: &sqlx::PgPool,
    game_id: Uuid,
    joined_at: DateTime<Utc>,
    id: Uuid,
) -> AppResult<i64> {
    let pos: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM game_participants
        WHERE game_id = $1
          AND status = 'waiting'
          AND (joined_at < $2 OR (joined_at = $2 AND id <= $3))
        "#,
    )
    .bind(game_id)
    .bind(joined_at)
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(pos)
}
