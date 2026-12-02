# Resumo do banco de dados — Pelada

**SGBD:** PostgreSQL 16. Organizar pelada pelo WhatsApp gera desistências, falta de confirmação e confusão de pagamento; o banco vira a fonte única da verdade e barra dados inválidos sozinho.

A explicação de cada linha dos scripts e de cada comando Docker está em [EXPLICACAO.md](EXPLICACAO.md).

## Resumo de 1 minuto (para falar ao professor)

> "O Pelada organiza peladas por um link: o organizador cria o jogo e cada pessoa entra só com o nome. O banco é PostgreSQL 16, com 10 tabelas no singular e em snake_case.
>
> O organizador, app_user, é especializado em duas formas de login, senha e Google, cada uma 1:1 com PK igual à FK. A pelada, game, é 1:N com o organizador e com o esporte. A inscrição, game_participant, e o time são entidades fracas da pelada, com PK composta. O pagamento é 1:1 com a inscrição, e as posições preferidas são N:M, resolvidas por uma tabela associativa.
>
> As regras ficam no banco: CHECK para preço, vagas, status e datas; UNIQUE para e-mail e link; e um trigger que impede passar do limite de vagas. No ON DELETE, usamos CASCADE nas entidades fracas, RESTRICT para proteger organizador e pagamento, e SET NULL no time. Na demo, o banco recusa 13 tentativas inválidas."

## Tabelas

| Tabela | Papel | PK | Regras principais |
|---|---|---|---|
| `app_user` | Organizador (supertipo) | `user_id` | e-mail `UNIQUE` e com formato válido; `is_verified BOOLEAN DEFAULT FALSE` |
| `password_credential` | Subtipo: login por senha (1:1) | `user_id` = FK | só aceita hash Argon2; `CASCADE` |
| `google_credential` | Subtipo: login Google (1:1) | `user_id` = FK | `google_sub UNIQUE`; `CASCADE` |
| `sport` | Domínio de esportes | `sport_id` | nome `UNIQUE`; jogadores por time > 0 |
| `game` | A pelada | `game_id` | preço ≥ 0 em `NUMERIC(8,2)`; 2 a 100 vagas; status `open/cancelled/finished`; fim depois do início; `share_code UNIQUE`; FKs com `RESTRICT` |
| `team` | Time (entidade fraca de `game`) | `(game_id, team_no)` | nome único na pelada; `CASCADE` |
| `game_participant` | Inscrição (entidade fraca de `game`) | `(game_id, participant_no)` | token `UNIQUE`; status `confirmed/waiting/cancelled`; só confirmado entra em time; FK para time com `SET NULL (team_no)` |
| `payment` | Pagamento (1:1 com a inscrição) | `(game_id, participant_no)` = FK | valor > 0; método `simulated/pix`; `RESTRICT` |
| `position` | Domínio de posições | `position_id` | código `UNIQUE` |
| `participant_position` | Posições preferidas (N:M) | `(game_id, participant_no, position_id)` | PK composta impede duplicata |

## Relacionamentos

- **1:1:** `app_user` ↔ credenciais; inscrição ↔ `payment` (PK = FK).
- **1:N:** organizador → peladas; esporte → peladas; pelada → times e inscrições; time → jogadores.
- **N:M:** inscrição ↔ posição, via `participant_position`.
- **Entidades fracas:** `team` e `game_participant`.
- **Especialização sobreposta:** `app_user` → `password_credential` e `google_credential`.

## ON DELETE

| FK | Política | Motivo |
|---|---|---|
| credenciais → `app_user` | `CASCADE` | Não existem sem a conta. |
| `team`, `game_participant` → `game` | `CASCADE` | Entidades fracas. |
| `game` → `app_user`, `sport` | `RESTRICT` | Organizador ou esporte em uso não some. |
| `payment` → `game_participant` | `RESTRICT` | Pelada paga não pode ser apagada, só cancelada. |
| `game_participant` → `team` | `SET NULL (team_no)` | Time desfeito: o jogador continua inscrito. |
| `participant_position` → inscrição / `position` | `CASCADE` / `RESTRICT` | A preferência segue a inscrição; posição em uso fica. |

## Trigger

`trg_check_capacity`: antes de inserir ou mudar o status de uma inscrição, só aceita pelada `open` e não deixa os confirmados passarem de `max_players`. Usa `FOR UPDATE` para que duas inscrições ao mesmo tempo não furem o limite.
