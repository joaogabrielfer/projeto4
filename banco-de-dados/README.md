# Banco de dados físico — Pelada

**SGBD:** PostgreSQL 16 (compatível com 15+; usa `ON DELETE SET NULL (coluna)`, que existe a partir do 15).

| Arquivo | O que faz |
|---|---|
| `ddl.sql` | Recria o schema `pelada` do zero: 10 tabelas, constraints nomeadas, 3 triggers de regra de negócio e 1 view. |
| `seed_dml.sql` | Carga coerente (≥ 3 linhas por tabela), com datas relativas a `now()`. Ao final mostra `v_game_summary`. |
| `demo_violacoes.sql` | 16 comandos inválidos que o banco recusa e 3 casos válidos (SET NULL, CASCADE e promoção da espera). |

O resumo do modelo (tabelas, relacionamentos, ON DELETE e correções) está em [RESUMO.md](RESUMO.md).

Tudo fica no schema `pelada`, separado das tabelas `public` que o app usa. Rodar os scripts não afeta o app.

## Como rodar

Com `psql` instalado:

```bash
psql -d postgres -v ON_ERROR_STOP=1 -f banco-de-dados/ddl.sql
psql -d postgres -v ON_ERROR_STOP=1 -f banco-de-dados/seed_dml.sql
psql -d postgres -f banco-de-dados/demo_violacoes.sql        # sem ON_ERROR_STOP: os erros são esperados
```

Sem `psql`, usando um PostgreSQL descartável no Docker:

```bash
docker run -d --rm --name pg-aula -e POSTGRES_PASSWORD=x -v "$PWD/banco-de-dados":/sql:ro postgres:16-alpine
docker exec pg-aula psql -U postgres -v ON_ERROR_STOP=1 -f /sql/ddl.sql
docker exec pg-aula psql -U postgres -v ON_ERROR_STOP=1 -f /sql/seed_dml.sql
docker exec pg-aula psql -U postgres -f /sql/demo_violacoes.sql
docker exec -it pg-aula psql -U postgres -c "SET search_path TO pelada" -c "\dt"
docker stop pg-aula
```
