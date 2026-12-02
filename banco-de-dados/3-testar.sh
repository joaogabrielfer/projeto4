#!/usr/bin/env bash
docker exec pg-aula sh -c "psql -U postgres -q -v VERBOSITY=terse -f /sql/demo_violacoes.sql 2>&1"
