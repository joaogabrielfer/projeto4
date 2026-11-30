# syntax=docker/dockerfile:1

# --- Stage 1: Build Svelte SPA (same-origin /api) ---
# Static HTML/CSS/JS output is architecture-independent, so always run Node natively on BUILDPLATFORM.
FROM --platform=$BUILDPLATFORM node:22-alpine AS frontend-builder
WORKDIR /frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
ENV VITE_API_URL=""
RUN npm run build

# --- Stage 2: Build Rust backend with cargo-chef ---
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/migrations ./migrations
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS backend-builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/migrations ./migrations
RUN cargo build --release --bin backend

# --- Stage 3: Slim application runtime (Rust API + Svelte SPA) ---
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --shell /usr/sbin/nologin appuser

WORKDIR /app
COPY --from=backend-builder /app/target/release/backend /usr/local/bin/backend
COPY --from=frontend-builder /frontend/dist /app/static

USER appuser
ENV PORT=8080
ENV STATIC_DIR=/app/static
EXPOSE 8080

CMD ["backend"]
