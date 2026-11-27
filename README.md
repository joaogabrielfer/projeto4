# Pelada

Web application for organizing amateur pickup games (*peladas*). Organizers create games and share a public invite link; players join directly from their phone with just a name (no signup required), track open spots and waitlist order, cancel with automatic waitlist promotion, and simulate payment confirmation.

## Architecture

```text
frontend/ (Svelte 5 + Vite + TypeScript)  ──►  Cloudflare Pages
        │ HTTPS JSON API (Bearer JWT / X-Guest-Token)
        ▼
backend/  (Rust + Axum + SQLx)            ──►  Render (Docker)
        │ PostgreSQL (TLS)
        ▼
PostgreSQL 16                             ──►  Neon / local Docker Compose
```

## Features

- **Organizer accounts**: Register, login (Argon2id + HS256 JWT), create, edit, cancel, or finish games. Organizers are not auto-enrolled as players.
- **Shareable public links**: Each game gets a unique 8-character `share_code` (`/g/{share_code}`).
- **Frictionless guest participation**: Players enter only their name. The backend issues a 256-bit random `X-Guest-Token` (stored as a SHA-256 hash in PostgreSQL, never exposed publicly) so guests can check, pay, or cancel only their own registration.
- **Concurrency-safe capacity & waitlist**: All joins, cancellations, and capacity edits serialize on the game row (`SELECT ... FOR UPDATE`), preventing overbooking and atomically promoting waitlisted players in `(joined_at, id)` order on cancellation or capacity increase.
- **Simulated payment**: Confirmed players can click **"Simular pagamento"** (clearly labeled as a simulation) to switch their status from `pending` to `paid`.

## Repository Layout

```text
.
├── backend/             # Rust + Axum + SQLx API, migrations, tests, Dockerfile
├── frontend/            # Mobile-first Svelte 5 + Vite SPA
├── docs/
│   ├── spec.md          # Functional specification
│   └── backend.md       # Backend architecture, schema, API reference, deployment guide
├── docker-compose.yml   # Local PostgreSQL 16 + containerized backend API
└── .env.example         # Backend environment variable template
```

## Quick Start (Local Development)

### 1. Environment

```bash
cp .env.example .env
```

### 2. Start PostgreSQL (or full backend stack)

```bash
# Postgres only (run backend via cargo):
docker compose up -d postgres

# Or Postgres + containerized Rust API:
docker compose up --build
```

### 3. Run the Backend

Migrations run automatically on startup.

```bash
cd backend
cargo run
```

Health check:

```bash
curl http://localhost:8080/api/health
```

### 4. Run the Frontend

```bash
cd frontend
npm install
npm run dev
```

Open `http://localhost:5173` (Vite proxies `/api/*` to `http://localhost:8080` automatically).

## Running Tests & Checks

### Backend

```bash
cd backend
# Unit tests + offline router/CORS/auth tests (no DB required)
cargo test

# Full PostgreSQL integration tests (requires running Postgres)
cargo test -- --ignored

# Linter
cargo clippy --all-targets
```

### Frontend

```bash
cd frontend
npm run check
npm run build
```

## Standalone Docker Image (Docker Hub)

The root [Dockerfile](Dockerfile) builds a self-contained image bundling the compiled Svelte frontend (`STATIC_DIR=/app/static`), the Rust backend, and an embedded PostgreSQL 16 fallback when `DATABASE_URL` is not provided.

### Build & publish to Docker Hub

```bash
docker login
docker build -t <your-dockerhub-user>/pelada:latest .
docker push <your-dockerhub-user>/pelada:latest
```

### Run anywhere with one command (no `docker-compose.yml` required)

```bash
docker run --rm -p 8080:8080 <your-dockerhub-user>/pelada:latest
```

Then open `http://localhost:8080`. If you pass `-e DATABASE_URL=...` and `-e JWT_SECRET=...`, the container skips embedded PostgreSQL and connects directly to your external database.

## Deployment ($0 Target)

See [docs/backend.md](docs/backend.md) for the full configuration reference:

1. **PostgreSQL (Neon)**: Create a free project and copy the connection string (`?sslmode=require`).
2. **Backend (Render)**: Create a Web Service with Root Directory `backend`, Runtime `Docker`, and set `DATABASE_URL`, `JWT_SECRET`, and `CORS_ORIGINS=https://<your-site>.pages.dev`.
3. **Frontend (Cloudflare Pages)**: Connect the repo with Root Directory `frontend`, Build Command `npm run build`, Output Directory `dist`, and set `VITE_API_URL=https://<your-api>.onrender.com`. (`frontend/public/_redirects` handles SPA deep-link routing.)
