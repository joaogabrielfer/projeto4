# Backend Documentation

Technical reference for the Peladas MVP backend API.

## 1. Tech Stack

- **Language / Runtime:** Rust + Tokio
- **HTTP Framework:** Axum + `tower-http` (CORS, tracing, timeouts)
- **Database:** PostgreSQL 16
- **DB Driver & Migrations:** `sqlx` (runtime queries via `query` / `query_as`, `tls-rustls`, embedded `sqlx::migrate!`)
- **Organizer Auth:** Argon2id password hashing (`argon2`) + HMAC-SHA256 JWT (`jsonwebtoken`)
- **Guest Auth:** 32-byte CSPRNG token (base64url) stored as SHA-256 hash (`sha2`)
- **Serialization / Types:** `serde`, `serde_json`, `uuid`, `chrono`
- **Containerization:** Multi-stage `Dockerfile` (`cargo-chef`) + `docker-compose.yml`

---

## 2. Repository & Module Layout

Monorepo layout:

```text
.
├── docs/
│   ├── spec.md              # Product & functional specification
│   └── backend.md           # This document
├── backend/
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── migrations/          # Versioned SQLx migrations (0001_..., 0002_...)
│   ├── src/
│   │   ├── main.rs          # Entrypoint: config, PgPool, migrations, router, server
│   │   ├── config.rs        # Typed environment configuration
│   │   ├── error.rs         # Unified AppError -> JSON HTTP response mapping
│   │   ├── state.rs         # Shared AppState (PgPool, Config)
│   │   ├── auth/            # Argon2 helpers, JWT issue/verify, Axum extractors
│   │   ├── models/          # DB row structs & request/response DTOs
│   │   ├── routes/          # Thin Axum handlers (health, auth, games, participants)
│   │   └── services/        # Business logic & DB transactions
│   └── tests/               # Integration tests against PostgreSQL
├── frontend/                # Svelte + Vite SPA (added later)
├── docker-compose.yml       # Local PostgreSQL (+ optional API container)
└── .env.example             # Documented environment variables
```

### Layering rule

- **Routes (`src/routes/`)** parse HTTP input (via Axum extractors), call a service function, and serialize the HTTP response. No raw SQL or business rules in handlers.
- **Services (`src/services/`)** own business rules, validation, and PostgreSQL transactions (`FOR UPDATE` locks, waitlist promotion).
- **Models (`src/models/`)** define database rows (`sqlx::FromRow`) and API request/response DTOs (`serde`). Never return raw DB structs that contain secrets (`password_hash`, `guest_token_hash`).

---

## 3. Environment Variables

| Variable | Required | Default | Description |
|---|---|---|---|
| `DATABASE_URL` | Yes | — | Postgres connection URL (e.g. `postgres://pelada:pelada@localhost:5432/pelada`); automatically disables sqlx statement caching on Neon `-pooler.` hosts |
| `DATABASE_URL_UNPOOLED` | No | — | Optional direct Postgres URL used exclusively for startup migrations when `DATABASE_URL` points to a transaction pooler (e.g. Neon) |
| `JWT_SECRET` | Yes | — | Secret key (>= 32 bytes) used to sign organizer JWTs |
| `JWT_EXP_HOURS` | No | `168` | Organizer JWT lifetime in hours (default 7 days) |
| `PORT` | No | `8080` | TCP port the HTTP server binds to (`0.0.0.0:$PORT`) |
| `CORS_ORIGINS` | No | `http://localhost:5173` | Comma-separated allowed browser origins |
| `STATIC_DIR` | No | — | Optional directory of built Svelte static files to serve with SPA fallback |
| `RUST_LOG` | No | `backend=debug,tower_http=info` | `tracing_subscriber` filter directive |

---

## 4. Database Schema & Invariants

### Tables

#### `users` (organizers)
| Column | Type | Constraints |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` |
| `name` | `TEXT` | `NOT NULL` |
| `email` | `TEXT` | `NOT NULL UNIQUE` (stored lowercased & trimmed) |
| `password_hash` | `TEXT` | `NOT NULL` (Argon2id PHC string) |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |

#### `games`
| Column | Type | Constraints |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` |
| `organizer_id` | `UUID` | `NOT NULL REFERENCES users(id)` |
| `name` | `TEXT` | `NOT NULL` |
| `description` | `TEXT` | nullable (optional notes, rules, gear reminders) |
| `sport` | `TEXT` | `NOT NULL` |
| `format` | `TEXT` | `NOT NULL` |
| `starts_at` | `TIMESTAMPTZ` | `NOT NULL` |
| `location_name` | `TEXT` | `NOT NULL` |
| `location_address` | `TEXT` | nullable |
| `max_players` | `INT` | `NOT NULL CHECK (max_players > 0)` |
| `price_cents` | `INT` | `NOT NULL CHECK (price_cents >= 0)` |
| `status` | `TEXT` | `NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'cancelled', 'finished'))` |
| `share_code` | `TEXT` | `NOT NULL UNIQUE` (URL-safe random code, e.g. 8–10 chars) |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |

Indexes:
- `idx_games_organizer_id` on `games (organizer_id, starts_at DESC)`
- Unique index on `games (share_code)` (from `UNIQUE`)

#### `game_participants`
| Column | Type | Constraints |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` |
| `game_id` | `UUID` | `NOT NULL REFERENCES games(id) ON DELETE CASCADE` |
| `guest_name` | `TEXT` | `NOT NULL` |
| `guest_token_hash` | `TEXT` | `NOT NULL UNIQUE` (hex-encoded SHA-256) |
| `status` | `TEXT` | `NOT NULL CHECK (status IN ('confirmed', 'waiting', 'cancelled'))` |
| `payment_status` | `TEXT` | `NOT NULL DEFAULT 'pending' CHECK (payment_status IN ('pending', 'paid'))` |
| `joined_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |
| `updated_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |

Indexes:
- `idx_participants_game_status_order` on `game_participants (game_id, status, joined_at ASC, id ASC)` — speeds up counting confirmed players and fetching the next waitlisted player.
- Unique index on `game_participants (guest_token_hash)` (from `UNIQUE`).

---

### Concurrency & Business Invariants

All state transitions that depend on game capacity **must run inside a single PostgreSQL transaction** that begins by locking the parent game row:

```sql
SELECT id, max_players, status
FROM games
WHERE id = $1
FOR UPDATE;
```

This row-level lock serializes concurrent mutations on the same game while allowing operations on other games to run in parallel.

1. **Joining a game**:
   - Reject if `games.status != 'open'`.
   - Reject if trimmed `guest_name` is empty.
   - If the client sends an existing valid `X-Guest-Token` belonging to an **active** (`confirmed` or `waiting`) participant of this same game, return that existing participation idempotently without creating a duplicate.
   - Count rows where `game_id = $1 AND status = 'confirmed'`.
   - If `confirmed_count < max_players`, insert with `status = 'confirmed'`; otherwise `status = 'waiting'`.
   - Generate a fresh 32-byte random token, store `SHA-256(token)` in `guest_token_hash`, and return the raw token **once** in the response.

2. **Cancelling a participation**:
   - Look up participant by `(game_id, guest_token_hash)`.
   - Reject if game is not `open` or participant is already `cancelled`.
   - Set participant `status = 'cancelled'`, `updated_at = now()`.
   - If the participant was `confirmed`, promote the first waitlisted participant:
     ```sql
     SELECT id
     FROM game_participants
     WHERE game_id = $1 AND status = 'waiting'
     ORDER BY joined_at ASC, id ASC
     LIMIT 1;
     ```
     Update that row to `status = 'confirmed'`, `updated_at = now()`.

3. **Re-joining after cancelling**:
   - A cancelled participant who joins again gets a **new row and a new token** (treated as a fresh entry respecting current capacity/waitlist order). The old cancelled row remains for history/metrics.

4. **Editing `max_players`**:
   - Lock the game row (`FOR UPDATE`).
   - Count `confirmed` participants.
   - If `new_max_players < confirmed_count`, reject with `409 Conflict`.
   - If `new_max_players > confirmed_count` and the game is `open`, auto-promote up to `new_max_players - confirmed_count` participants from `waiting` in `(joined_at ASC, id ASC)` order.

5. **Mock payment**:
   - Allowed only by the participant identified by `X-Guest-Token`.
   - Allowed only when `games.status = 'open'` and `participant.status = 'confirmed'`.
   - Sets `payment_status = 'paid'`, `updated_at = now()` (idempotent if already `paid`).

6. **Organizer participation**:
   - Creating a game does **not** create a `game_participants` row for the organizer. If the organizer wants to play, they join via the normal guest flow.

---

## 5. Auth & Security Model

### Organizers (JWT Bearer)
- Passwords hashed with `Argon2id` and a per-user random salt.
- Login/register returns a signed JWT (`HS256`) containing `sub` (`user_id`), `iat`, and `exp`.
- Protected organizer routes require header:
  ```http
  Authorization: Bearer <jwt>
  ```
- Every organizer mutation verifies `games.organizer_id == auth_user.id` (returns `403` or `404` otherwise).

### Guests (`X-Guest-Token`)
- Raw token: 32 random bytes encoded as URL-safe base64 without padding (43 chars).
- Server stores only `hex(SHA-256(raw_token))`.
- Guest-scoped endpoints require header:
  ```http
  X-Guest-Token: <raw_token>
  ```
- Tokens and token hashes are **never** returned in public game responses or organizer participant lists.

---

## 6. Error Response Format

All error responses share a consistent JSON shape:

```json
{
  "error": {
    "code": "GAME_CLOSED",
    "message": "This game is no longer accepting participants."
  }
}
```

Standard status code mapping:
- `400 Bad Request` — malformed JSON or validation failure (`VALIDATION_ERROR`)
- `401 Unauthorized` — missing/invalid JWT or `X-Guest-Token` (`UNAUTHORIZED`)
- `403 Forbidden` — authenticated user does not own the resource (`FORBIDDEN`)
- `404 Not Found` — game or participant not found (`NOT_FOUND`)
- `409 Conflict` — duplicate email, capacity below confirmed count, game closed/cancelled, invalid state transition (`CONFLICT`)
- `500 Internal Server Error` — unexpected DB/internal failure (log full details via `tracing`, return generic message to client)

---

## 7. API Reference

All routes live under `/api`.

### Health
| Method & Path | Auth | Description |
|---|---|---|
| `GET /api/health` | None | Liveness & DB readiness check. Returns `200 { "status": "ok" }`. |

### Organizer Auth
| Method & Path | Auth | Description |
|---|---|---|
| `POST /api/auth/register` | None | Create organizer account. Body: `{ name, email, password }`. Returns `201 { token, user }`. |
| `POST /api/auth/login` | None | Authenticate organizer. Body: `{ email, password }`. Returns `200 { token, user }`. |
| `GET /api/auth/me` | Organizer JWT | Return current organizer profile `{ id, name, email, created_at }`. |

### Games (Organizer)
| Method & Path | Auth | Description |
|---|---|---|
| `POST /api/games` | Organizer JWT | Create a new game (generates unique `share_code`). Returns `201 GameResponse` (includes `confirmed_count`, `waiting_count`, `paid_count`, `spots_available`). |
| `GET /api/me/games` | Organizer JWT | List games created by the authenticated organizer ordered by `starts_at DESC`, including spot/payment counts. |
| `PATCH /api/games/{id}` | Organizer JWT (owner) | Partially edit an `open` game or set `status` (`cancelled` / `finished`). Explicit `null` clears optional fields (`description`, `location_address`). Auto-promotes waitlist if `max_players` increases. |
| `GET /api/games/{id}/participants` | Organizer JWT (owner) | Returns `{ game, confirmed, waiting, cancelled }` with `payment_status` and `waitlist_position`, never exposing tokens. |

### Public Game & Guest Participation
| Method & Path | Auth | Description |
|---|---|---|
| `GET /api/g/{share_code}` | None | Returns `{ game, confirmed, waiting }` with spot counts and participant names/timestamps/payment status (never tokens). |
| `POST /api/g/{share_code}/participants` | Optional `X-Guest-Token` | Join game with `{ guest_name }`. Returns `201 { participant, guest_token, recovered: false }` (or `200 { participant, recovered: true }` if recovering active registration via header). |
| `GET /api/g/{share_code}/participants/me` | `X-Guest-Token` | Retrieve the caller's own `ParticipantResponse` including `waitlist_position` (if `waiting`). |
| `POST /api/g/{share_code}/participants/me/cancel` | `X-Guest-Token` | Cancel own participation; returns `{ participant, promoted_participant_id }` and atomically promotes first waitlisted player if caller was `confirmed`. |
| `POST /api/g/{share_code}/participants/me/mock-payment` | `X-Guest-Token` | Mark own confirmed participation as `payment_status = "paid"`. Returns `ParticipantResponse`. |

---

## 8. Local Development

### Prerequisites
- Rust toolchain (`rustup`, `cargo`)
- Docker + Docker Compose (or Podman)

### Running locally

1. Copy `.env.example` to `.env`:
   ```bash
   cp .env.example .env
   ```
2. Start PostgreSQL (or the full containerized stack with `docker compose up --build`):
   ```bash
   docker compose up -d postgres
   ```
3. Run the backend directly (migrations execute automatically on startup):
   ```bash
   cd backend
   cargo run
   ```
4. Verify health endpoint:
   ```bash
   curl http://localhost:8080/api/health
   ```
5. Run tests:
   ```bash
   cd backend
   # Unit + offline router/CORS/auth tests (no DB required)
   cargo test

   # Full end-to-end PostgreSQL integration tests (requires running Postgres)
   cargo test -- --ignored
   ```

---

## 9. Production Deployment ($0 Target)

| Layer | Service | Setup |
|---|---|---|
| **Database** | **Neon** (Free Tier) | Create a Postgres project and copy the pooled/direct connection string with `?sslmode=require`. |
| **Backend** | **Render** (Free Web Service) | Connect GitHub repo, set Root Directory to `backend` and Environment to `Docker`. Set env vars: `DATABASE_URL`, `JWT_SECRET`, `CORS_ORIGINS=https://<your-site>.pages.dev`. |
| **Frontend** | **Cloudflare Pages** (Free) | Connect GitHub repo, set Root Directory to `frontend`, Build Command to `npm run build`, Output Directory to `dist`. Set `VITE_API_URL=https://<your-api>.onrender.com`. |

> **Note on Render free tier:** Free web services spin down after 15 minutes of inactivity and take ~30–60s to wake on the first request. Neon auto-wakes in a few hundred milliseconds.
