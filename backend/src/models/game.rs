use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    Open,
    Cancelled,
    Finished,
}

impl GameStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Cancelled => "cancelled",
            Self::Finished => "finished",
        }
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GameRow {
    pub id: Uuid,
    pub organizer_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub sport: String,
    pub format: String,
    pub starts_at: DateTime<Utc>,
    pub location_name: String,
    pub location_address: Option<String>,
    pub max_players: i32,
    pub price_cents: i32,
    pub status: String,
    pub share_code: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GameWithCountsRow {
    pub id: Uuid,
    pub organizer_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub sport: String,
    pub format: String,
    pub starts_at: DateTime<Utc>,
    pub location_name: String,
    pub location_address: Option<String>,
    pub max_players: i32,
    pub price_cents: i32,
    pub status: String,
    pub share_code: String,
    pub created_at: DateTime<Utc>,
    pub confirmed_count: i64,
    pub waiting_count: i64,
    pub paid_count: i64,
}

#[derive(Debug, Clone, Copy, Default, sqlx::FromRow)]
pub struct GameCounts {
    pub confirmed_count: i64,
    pub waiting_count: i64,
    pub paid_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameResponse {
    pub id: Uuid,
    pub organizer_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub sport: String,
    pub format: String,
    pub starts_at: DateTime<Utc>,
    pub location_name: String,
    pub location_address: Option<String>,
    pub max_players: i32,
    pub price_cents: i32,
    pub status: String,
    pub share_code: String,
    pub created_at: DateTime<Utc>,
    pub confirmed_count: i64,
    pub waiting_count: i64,
    pub paid_count: i64,
    pub spots_available: i64,
}

impl GameResponse {
    pub fn from_row_and_counts(row: GameRow, counts: GameCounts) -> Self {
        let spots_available = (i64::from(row.max_players) - counts.confirmed_count).max(0);
        Self {
            id: row.id,
            organizer_id: row.organizer_id,
            name: row.name,
            description: row.description,
            sport: row.sport,
            format: row.format,
            starts_at: row.starts_at,
            location_name: row.location_name,
            location_address: row.location_address,
            max_players: row.max_players,
            price_cents: row.price_cents,
            status: row.status,
            share_code: row.share_code,
            created_at: row.created_at,
            confirmed_count: counts.confirmed_count,
            waiting_count: counts.waiting_count,
            paid_count: counts.paid_count,
            spots_available,
        }
    }
}

impl From<GameWithCountsRow> for GameResponse {
    fn from(row: GameWithCountsRow) -> Self {
        let spots_available = (i64::from(row.max_players) - row.confirmed_count).max(0);
        Self {
            id: row.id,
            organizer_id: row.organizer_id,
            name: row.name,
            description: row.description,
            sport: row.sport,
            format: row.format,
            starts_at: row.starts_at,
            location_name: row.location_name,
            location_address: row.location_address,
            max_players: row.max_players,
            price_cents: row.price_cents,
            status: row.status,
            share_code: row.share_code,
            created_at: row.created_at,
            confirmed_count: row.confirmed_count,
            waiting_count: row.waiting_count,
            paid_count: row.paid_count,
            spots_available,
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PublicParticipantResponse {
    pub id: Uuid,
    pub guest_name: String,
    pub status: String,
    pub payment_status: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicGameResponse {
    pub game: GameResponse,
    pub confirmed: Vec<PublicParticipantResponse>,
    pub waiting: Vec<PublicParticipantResponse>,
}

#[derive(Debug, Deserialize)]
pub struct CreateGameRequest {
    pub name: String,
    pub description: Option<String>,
    pub sport: String,
    pub format: String,
    pub starts_at: DateTime<Utc>,
    pub location_name: String,
    pub location_address: Option<String>,
    pub max_players: i32,
    pub price_cents: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateGameRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_nullable")]
    pub description: Option<Option<String>>,
    pub sport: Option<String>,
    pub format: Option<String>,
    pub starts_at: Option<DateTime<Utc>>,
    pub location_name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_nullable")]
    pub location_address: Option<Option<String>>,
    pub max_players: Option<i32>,
    pub price_cents: Option<i32>,
    pub status: Option<GameStatus>,
}

/// Distinguishes a missing JSON field (`None`) from an explicit `null` (`Some(None)`)
/// or a string value (`Some(Some(val))`) in PATCH requests.
fn deserialize_optional_nullable<'de, D>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Some(Option::<String>::deserialize(deserializer)?))
}
