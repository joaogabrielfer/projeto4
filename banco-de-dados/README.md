# Banco de dados físico — Pelada

**SGBD:** PostgreSQL 16

| Arquivo | O que faz |
|---|---|
| `ddl.sql` | Cria o schema `pelada`: 10 tabelas, constraints nomeadas e 1 trigger de lotação. |
| `seed_dml.sql` | Insere no mínimo 3 linhas por tabela e mostra um resumo por pelada. |
| `demo_violacoes.sql` | 13 comandos inválidos que o banco recusa e 3 casos válidos (SET NULL, CASCADE e promoção da espera). |

O resumo do modelo (com a fala de 1 minuto) está em [RESUMO.md](RESUMO.md), e a explicação linha a linha dos scripts e dos comandos Docker está em [EXPLICACAO.md](EXPLICACAO.md).

## Como rodar (na pasta raiz do projeto)

```bash
docker run -d --rm --name pg-aula -e POSTGRES_PASSWORD=x -v "$PWD/banco-de-dados":/sql:ro postgres:16-alpine
docker exec pg-aula psql -U postgres -v ON_ERROR_STOP=1 -f /sql/ddl.sql
docker exec pg-aula psql -U postgres -c "SET search_path TO pelada" -c "\dt"
docker exec pg-aula psql -U postgres -v ON_ERROR_STOP=1 -f /sql/seed_dml.sql
docker exec pg-aula psql -U postgres -f /sql/demo_violacoes.sql
docker stop pg-aula
```
