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
├── backend/                  # Rust + Axum + SQLx API, migrations, tests, API-only Dockerfile
├── frontend/                 # Mobile-first Svelte 5 + Vite SPA
├── db/
│   └── Dockerfile            # Custom PostgreSQL 16 image with schema init scripts & healthcheck
├── Dockerfile                # Application image (Rust backend + compiled Svelte SPA)
├── docker-compose.yml        # Local 2-container build & run (db + app + persistent volume)
├── docker-compose.hub.yml    # Standalone Compose file pulling published Docker Hub images
├── .github/workflows/        # Multi-arch Docker Hub publish workflow
├── docs/
│   ├── spec.md               # Functional specification
│   └── backend.md            # Backend architecture, schema, API reference, deployment guide
└── .env.example              # Backend environment variable template
```

## Quick Start (Local Development)

### 1. Environment

```bash
cp .env.example .env
```

### 2. Run the Full 2-Container Stack with Docker Compose

```bash
docker compose up --build
```

Open `http://localhost:8080`. Stopping and restarting (`docker compose down && docker compose up`) preserves all data in the `postgres_data` volume.

> The app image bundles a **compiled** copy of the frontend. Plain `docker compose up` reuses the last built image, so frontend or backend changes only show up after `docker compose up --build`.

### Iterating on the Frontend (hot reload)

Keep the backend in Docker and run Vite on the host. Saved `.svelte`/`.css`/`.ts` changes appear instantly in the browser, with no rebuild:

```bash
docker compose up -d          # API + DB on http://localhost:8080 (leave running)
cd frontend
npm install                   # first time only
npm run dev                   # open http://localhost:5173
```

Vite proxies `/api/*` to `http://localhost:8080`. Use **port 5173** while developing. Port 8080 keeps serving the frontend baked into the image until you run `docker compose up --build` again.

### 3. Or Run Backend & Frontend Separately

Start only Postgres:

```bash
docker compose up -d db
```

Run the backend (migrations execute automatically on startup):

```bash
cd backend
cargo run
```

Run the frontend (Vite proxies `/api/*` to `http://localhost:8080`):

```bash
cd frontend
npm install
npm run dev
```

## Running Tests & Checks

### Backend

```bash
cd backend
# Unit tests + offline router/CORS/auth/SPA tests (no DB required)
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

## Publishing to Docker Hub (2 Images + Docker Compose)

This repository defines two separate Docker images:
1. **`<user>/pelada-db:latest`** ([db/Dockerfile](db/Dockerfile)) — PostgreSQL 16 initialized with the database schema and a healthcheck.
2. **`<user>/pelada-app:latest`** ([Dockerfile](Dockerfile)) — Compiled Rust/Axum API + Svelte SPA served from `/app/static`.

### Option A: Publish automatically via GitHub Actions (multi-arch `amd64` + `arm64`)

1. In your GitHub repo settings (**Settings → Secrets and variables → Actions**), add:
   - `DOCKERHUB_USERNAME`
   - `DOCKERHUB_TOKEN` (Docker Hub Personal Access Token with Read & Write permissions)
2. Run **Actions → Publish Docker Images → Run workflow** (or push a tag like `git tag v1.0.0 && git push origin v1.0.0`).

### Option B: Build & push manually

```bash
docker login
docker build -f db/Dockerfile -t <your-dockerhub-user>/pelada-db:latest .
docker build -f Dockerfile -t <your-dockerhub-user>/pelada-app:latest .
docker push <your-dockerhub-user>/pelada-db:latest
docker push <your-dockerhub-user>/pelada-app:latest
```

### Running from Docker Hub

Replace `DOCKERHUB_USER` in [docker-compose.hub.yml](docker-compose.hub.yml) with your Docker Hub username and run:

```bash
docker compose -f docker-compose.hub.yml up -d
```

Open `http://localhost:8080`. Restarting (`docker compose -f docker-compose.hub.yml down && docker compose -f docker-compose.hub.yml up -d`) keeps all database records intact in the `postgres_data` volume.

## Cloud Deployment ($0 Target)

See [docs/backend.md](docs/backend.md) for the full configuration reference:

1. **PostgreSQL (Neon)**: Create a free project and copy the connection string (`?sslmode=require`).
2. **Backend (Render)**: Create a Web Service with Root Directory `backend`, Runtime `Docker`, and set `DATABASE_URL`, `JWT_SECRET`, and `CORS_ORIGINS=https://<your-site>.pages.dev`.
3. **Frontend (Cloudflare Pages)**: Connect the repo with Root Directory `frontend`, Build Command `npm run build`, Output Directory `dist`, and set `VITE_API_URL=https://<your-api>.onrender.com`. (`frontend/public/_redirects` handles SPA deep-link routing.)
