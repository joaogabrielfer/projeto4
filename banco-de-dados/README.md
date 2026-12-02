# Banco de dados físico — Pelada

**SGBD:** PostgreSQL 16

| Arquivo | O que faz |
|---|---|
| `ddl.sql` | Cria o schema `pelada`: 10 tabelas, constraints nomeadas e 1 trigger de lotação. |
| `seed_dml.sql` | Insere no mínimo 3 linhas por tabela e mostra um resumo por pelada. |
| `demo_violacoes.sql` | 13 comandos inválidos que o banco recusa e 3 casos válidos (SET NULL, CASCADE e promoção da espera). |

O resumo do modelo (com a fala de 1 minuto) está em [RESUMO.md](RESUMO.md), e a explicação linha a linha dos scripts e dos comandos Docker está em [EXPLICACAO.md](EXPLICACAO.md).

## Como rodar

| Script | O que faz |
|---|---|
| `1-criar.sh` | Sobe um PostgreSQL 16 no Docker e roda o `ddl.sql`. |
| `2-popular.sh` | Roda o `seed_dml.sql`. |
| `3-testar.sh` | Roda o `demo_violacoes.sql`. |

Os comandos estão em [comandos.md](comandos.md), e o que esperar e falar em cada um está em [DEMO.md](DEMO.md).
