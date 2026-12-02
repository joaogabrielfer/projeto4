# Resumo do banco de dados — Pelada

**SGBD:** PostgreSQL 16. É o mesmo do app em produção (Neon) e tem CHECK com expressão regular, `NUMERIC` exato, `TIMESTAMPTZ`, `IDENTITY` e `ON DELETE SET NULL (coluna)`.
**Scripts:** `banco-de-dados/ddl.sql`, `banco-de-dados/seed_dml.sql`, `banco-de-dados/demo_violacoes.sql`.

## O problema que o banco resolve

Hoje a lista da pelada vive num grupo de WhatsApp. Na pesquisa com 8 organizadores:
- 6 relataram desistências de última hora;
- 6 apontaram dificuldade para formar os times;
- 4 citaram falta de confirmação;
- 3 citaram problemas de cobrança.

O banco passa a ser a fonte única da verdade. Quem está confirmado, quem está na espera e quem pagou deixa de depender de alguém editar mensagens. As regras críticas (lotação, ordem da fila, valor cobrado) ficam garantidas pelo próprio SGBD.

## Diagrama

```mermaid
erDiagram
    app_user ||--o| password_credential : "1:1 (subtipo)"
    app_user ||--o| google_credential   : "1:1 (subtipo)"
    app_user ||--o{ game                : organiza
    sport    ||--o{ game                : "é de"
    game     ||--o{ team                : "possui (fraca)"
    game     ||--o{ game_participant    : "recebe (fraca)"
    team     |o--o{ game_participant    : escala
    game_participant ||--o| payment     : "1:1"
    game_participant ||--o{ participant_position : prefere
    position ||--o{ participant_position : "N:M"
```

## Tabelas

| # | Tabela | Papel | PK | Principais regras |
|---|---|---|---|---|
| 1 | `app_user` | Organizador com conta (supertipo) | `user_id` identity | e-mail `UNIQUE`, em minúsculas e com formato válido (CHECK); nome não vazio |
| 2 | `password_credential` | Subtipo: login por senha | `user_id` (PK = FK) | só aceita hash Argon2 (`CHECK LIKE '$argon2%'`); `CASCADE` |
| 3 | `google_credential` | Subtipo: login Google | `user_id` (PK = FK) | `google_sub UNIQUE`; `CASCADE` |
| 4 | `sport` | Domínio de esportes | `sport_id` | nome `UNIQUE`; `players_per_team` entre 1 e 15 |
| 5 | `game` | A pelada (evento) | `game_id` identity | `share_code UNIQUE` com 8 caracteres `[a-z0-9]`; `max_players` entre 2 e 100; `price NUMERIC(8,2) ≥ 0`; status em `open/cancelled/finished`; `ends_at > starts_at`; FK do organizador e do esporte com `RESTRICT` |
| 6 | `team` | Time sorteado (**entidade fraca** de `game`) | `(game_id, team_no)` | nome único dentro da pelada; `CASCADE` com a pelada |
| 7 | `game_participant` | Inscrição do convidado (**entidade fraca** de `game`) | `(game_id, participant_no)` | `guest_token_hash` `UNIQUE` (SHA-256, 64 hex); status em `confirmed/waiting/cancelled`; `cancelled_at` preenchido se e somente se cancelado; só confirmado pode ter time; FK composta para `team` com `SET NULL (team_no)` |
| 8 | `payment` | Pagamento da inscrição (**1:1**) | `(game_id, participant_no)` (PK = FK) | `amount NUMERIC(8,2) > 0`; método `simulated/pix`; status `pending/confirmed/refunded`; `confirmed_at` coerente com o status; FK com `RESTRICT` |
| 9 | `position` | Domínio de posições | `position_id` | `code` e `name` `UNIQUE` |
| 10 | `participant_position` | Posições preferidas (**N:M**) | `(game_id, participant_no, position_id)` | PK composta impede duplicata; preferência de 1 a 3, `UNIQUE` por jogador |

## Relacionamentos cobertos

- **1:1:** `app_user` ↔ `password_credential` e `google_credential`, e `game_participant` ↔ `payment`. Nos três, a PK da tabela dependente é também a FK.
- **1:N:** `app_user` → `game`, `sport` → `game`, `game` → `team`, `game` → `game_participant`, `team` → `game_participant`.
- **N:M:** `game_participant` ↔ `position`, resolvido pela tabela associativa `participant_position`.
- **Entidades fracas:** `team` e `game_participant`. A PK composta inclui `game_id`, e a FK tem `ON DELETE CASCADE`.
- **Especialização/generalização:** `app_user` (supertipo) se especializa por forma de autenticação, em `password_credential` e `google_credential`.
  - Mapeamento: uma tabela por subtipo, com PK = FK.
  - É **sobreposta**: uma conta pode ter senha e Google ao mesmo tempo.

## Políticas de ON DELETE (e por quê)

| FK | Política | Justificativa de negócio |
|---|---|---|
| credenciais → `app_user` | `CASCADE` | Credencial não existe sem a conta. |
| `game` → `app_user` | `RESTRICT` | Não se apaga organizador com peladas: o histórico e o financeiro precisam continuar consistentes. |
| `game` → `sport` | `RESTRICT` | Não se remove um esporte que está em uso. |
| `team`, `game_participant` → `game` | `CASCADE` | São entidades fracas: sem a pelada, não fazem sentido. |
| `game_participant` → `team` | `SET NULL (team_no)` | Se o time é desfeito, o jogador continua inscrito, só fica sem time. |
| `payment` → `game_participant` | `RESTRICT` | Registro financeiro não pode sumir. Uma pelada que recebeu pagamento **não pode ser apagada**, só cancelada (`status`). |
| `participant_position` → inscrição | `CASCADE` | A preferência acompanha a inscrição. |
| `participant_position` → `position` | `RESTRICT` | Não se apaga uma posição que ainda é preferida por alguém. |

## Regras que precisam de trigger

Um CHECK só enxerga a própria linha. Estas regras envolvem outras linhas ou tabelas:

1. **`trg_game_participant_rules`**
   - Só aceita inscrição em pelada `open`.
   - Barra um `confirmed` além de `max_players`.
   - Usa `SELECT ... FOR UPDATE` na pelada: duas inscrições ao mesmo tempo não furam o limite.
2. **`trg_game_capacity_rules`:** não deixa reduzir `max_players` abaixo do número de confirmados.
3. **`trg_payment_rules`:** só aceita pagamento de inscrito confirmado e no valor exato do preço da pelada.

A view `v_game_summary` mostra por pelada: confirmados, espera, vagas livres, quantos pagaram e o total recebido.

## Correções em relação ao modelo lógico (spec do Módulo 1)

| Antes (modelo lógico/MVP) | Agora (modelo físico) | Motivo |
|---|---|---|
| Tabelas no plural: `users`, `games`, `game_participants` | Singular: `app_user`, `game`, `game_participant` | Padrão pedido. `user` é palavra reservada no PostgreSQL. |
| Preço em centavos (`INT`) | `price NUMERIC(8,2)` | Tipo exato para dinheiro. |
| `TEXT` em tudo | `VARCHAR(n)` com limites reais e `CHAR(8)`/`CHAR(64)` para códigos de tamanho fixo | Tipagem criteriosa. |
| Esporte em texto livre | Tabela `sport` | Evita "Futebol", "futebol" e "fut" como valores diferentes. |
| `password_hash` ou `auth_provider_id` na mesma tabela | Especialização em `password_credential` e `google_credential` | Evita colunas nulas e permite as duas formas de login. |
| `payment_status` dentro da inscrição | Tabela `payment` 1:1 | Guarda valor, método (simulado/PIX), estado e data de confirmação. Prepara o PIX. |
| PK UUID em inscrições | PK composta `(game_id, participant_no)` | Deixa explícito que a inscrição é entidade fraca da pelada. |
| Sem times nem posições | `team` (fraca) e `participant_position` (N:M) | Itens "Should/Could have" da spec. 6 de 8 organizadores citaram dificuldade de formar times. |
| Capacidade checada só pela API | Trigger no banco | O banco garante a regra mesmo se a aplicação falhar. |

## Dados de exemplo (seed)

- 4 organizadores, 3 credenciais por senha e 3 credenciais Google.
- 4 esportes e 5 posições.
- 4 peladas, uma em cada situação:
  - **Pelada 1:** lotada, com espera.
  - **Pelada 2:** aberta.
  - **Pelada 3:** grátis e encerrada.
  - **Pelada 4:** cancelada.
- 4 times e 19 inscrições.
- 6 pagamentos: simulados, PIX pendente, PIX confirmado e um reembolsado.
- 7 posições preferidas.
- O seed também simula o ciclo de vida: Diego desiste da pelada 1 e Gabriel, o primeiro da espera, é promovido.
