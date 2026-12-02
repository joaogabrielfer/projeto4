#!/usr/bin/env bash
docker exec pg-aula psql -U postgres -q -v ON_ERROR_STOP=1 -f /sql/seed_dml.sql
