#!/usr/bin/env bash
set -euo pipefail

EMBEDDED_PG=0
BACKEND_PID=""

cleanup() {
    if [[ -n "$BACKEND_PID" ]] && kill -0 "$BACKEND_PID" 2>/dev/null; then
        kill -TERM "$BACKEND_PID" 2>/dev/null || true
        wait "$BACKEND_PID" 2>/dev/null || true
    fi
    if [[ "$EMBEDDED_PG" -eq 1 ]]; then
        gosu postgres pg_ctl -D "$PGDATA" -m fast -w stop >/dev/null 2>&1 || true
    fi
}
trap cleanup TERM INT

if [[ -z "${DATABASE_URL:-}" ]]; then
    EMBEDDED_PG=1
    export PGDATA="${PGDATA:-/var/lib/postgresql/data}"
    mkdir -p "$PGDATA" /var/run/postgresql
    chown -R postgres:postgres "$PGDATA" /var/run/postgresql
    chmod 700 "$PGDATA"

    if [[ ! -s "$PGDATA/PG_VERSION" ]]; then
        echo "[entrypoint] Initializing embedded PostgreSQL database..."
        gosu postgres initdb -D "$PGDATA" --auth=trust --username=pelada >/dev/null
    fi

    echo "[entrypoint] Starting embedded PostgreSQL on 127.0.0.1:5432..."
    gosu postgres pg_ctl -D "$PGDATA" -o "-c listen_addresses=127.0.0.1 -p 5432" -w start >/dev/null

    if ! gosu postgres psql -U pelada -d postgres -tc "SELECT 1 FROM pg_database WHERE datname = 'pelada'" | grep -q 1; then
        gosu postgres createdb -U pelada pelada
    fi

    export DATABASE_URL="postgres://pelada@127.0.0.1:5432/pelada?sslmode=disable"
    export JWT_SECRET="${JWT_SECRET:-demo-only-jwt-secret-change-in-production-32-chars}"
fi

export PORT="${PORT:-8080}"
export STATIC_DIR="${STATIC_DIR:-/app/static}"

if [[ "$EMBEDDED_PG" -eq 0 ]]; then
    exec gosu appuser /usr/local/bin/backend
fi

gosu appuser /usr/local/bin/backend &
BACKEND_PID=$!
wait "$BACKEND_PID"
EXIT_CODE=$?
cleanup
exit "$EXIT_CODE"
