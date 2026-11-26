use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::game::GameResponse;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipantStatus {
    Confirmed,
    Waiting,
    Cancelled,
}

impl ParticipantStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Waiting => "waiting",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentStatus {
    Pending,
    Paid,
}

impl PaymentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Paid => "paid",
        }
    }
}

/// Raw database row. Intentionally does NOT implement `Serialize` so
/// `guest_token_hash` can never be leaked in an API response.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ParticipantRow {
    pub id: Uuid,
    pub game_id: Uuid,
    pub guest_name: String,
    pub guest_token_hash: String,
    pub status: String,
    pub payment_status: String,
    pub joined_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParticipantResponse {
    pub id: Uuid,
    pub game_id: Uuid,
    pub guest_name: String,
    pub status: String,
    pub payment_status: String,
    pub joined_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub waitlist_position: Option<i64>,
}

impl ParticipantResponse {
    pub fn from_row(row: ParticipantRow, waitlist_position: Option<i64>) -> Self {
        Self {
            id: row.id,
            game_id: row.game_id,
            guest_name: row.guest_name,
            status: row.status,
            payment_status: row.payment_status,
            joined_at: row.joined_at,
            updated_at: row.updated_at,
            waitlist_position,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct JoinGameRequest {
    pub guest_name: String,
}

#[derive(Debug, Serialize)]
pub struct JoinGameResponse {
    pub participant: ParticipantResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest_token: Option<String>,
    pub recovered: bool,
}

#[derive(Debug, Serialize)]
pub struct CancelParticipationResponse {
    pub participant: ParticipantResponse,
    pub promoted_participant_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct OrganizerParticipantsResponse {
    pub game: GameResponse,
    pub confirmed: Vec<ParticipantResponse>,
    pub waiting: Vec<ParticipantResponse>,
    pub cancelled: Vec<ParticipantResponse>,
}
