# syntax=docker/dockerfile:1

FROM postgres:16-alpine

ENV POSTGRES_USER=pelada \
    POSTGRES_PASSWORD=pelada \
    POSTGRES_DB=pelada

# Initialize the schema on first boot of an empty data volume.
# On subsequent restarts with an existing volume, PostgreSQL skips initdb automatically
# and preserves all persisted data.
COPY backend/migrations/ /docker-entrypoint-initdb.d/

HEALTHCHECK --interval=5s --timeout=5s --retries=10 --start-period=5s \
    CMD pg_isready -U "$POSTGRES_USER" -d "$POSTGRES_DB" || exit 1
