#!/usr/bin/env bash
cd "$(dirname "$0")"
docker rm -f pg-aula >/dev/null 2>&1
docker run -d --rm --name pg-aula -e POSTGRES_PASSWORD=x -v "$PWD":/sql:ro postgres:16-alpine >/dev/null
until docker exec pg-aula pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1; do sleep 1; done
docker exec pg-aula psql -U postgres -q -v ON_ERROR_STOP=1 -f /sql/ddl.sql
docker exec pg-aula psql -U postgres -c "SET search_path TO pelada" -c "\dt"
