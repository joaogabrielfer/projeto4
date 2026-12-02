# Demo ao vivo (2 minutos)

Rode da pasta raiz do projeto, um script por vez.

## 1. `1-criar.sh` (30 s)

**O que faz:** sobe um PostgreSQL 16 limpo no Docker e roda o `ddl.sql`.

**O que aparece:** um aviso `NOTICE: schema "pelada" does not exist` (normal, é a primeira vez) e a lista das 10 tabelas.

**O que falar:**
> "Subimos um PostgreSQL 16 do zero e rodamos o ddl.sql. Ele criou as 10 tabelas, com todas as chaves e regras. Nenhum erro: o script para no primeiro problema, e não parou."

## 2. `2-popular.sh` (20 s)

**O que faz:** roda o `seed_dml.sql`, que insere no mínimo 3 linhas em cada tabela.

**O que aparece:** uma tabela com as 3 peladas. A pelada 1 tem 6 vagas, 6 confirmados e 1 na espera. A pelada 3 está `finished`.

**O que falar:**
> "Carregamos os dados de exemplo. A pelada 1 está lotada, 6 de 6, com uma pessoa na espera. Vamos usar ela para testar as regras."

## 3. `3-testar.sh` (1 min 10)

**O que faz:** roda o `demo_violacoes.sql`, que tenta gravar 13 dados inválidos e depois mostra 3 casos que devem funcionar.

**O que aparece:** cada teste começa com `>>> TESTE N: ...`, depois o comando tentado e uma linha `ERROR` com o nome da regra que barrou. Os testes 1 a 13 devem dar erro; os testes 14 a 16 devem funcionar e mostram uma tabela.

| Teste | O que tenta | Quem barra |
|---|---|---|
| 1 | Preço negativo | `ck_game_price` |
| 2 | Termina antes de começar | `ck_game_dates` |
| 3 | Status "adiada" | `ck_game_status` |
| 4 | Link repetido | `uq_game_share_code` |
| 5 | E-mail repetido | `uq_app_user_email` |
| 6 | Senha sem hash | `ck_password_credential_argon2` |
| 7 | Organizador inexistente | `fk_game_app_user` |
| 8 | 7ª pessoa em 6 vagas | trigger: "Pelada 1 lotada" |
| 9 | Inscrição em pelada encerrada | trigger: "não está aberta" |
| 10 | Quem está na espera num time | `ck_game_participant_team` |
| 11 | Mesma posição duas vezes | `pk_participant_position` |
| 12 | Apagar organizador com pelada | `fk_game_app_user` (RESTRICT) |
| 13 | Apagar pelada com pagamento | `fk_payment_game_participant` (RESTRICT) |

**As tabelas do final (testes 14 a 16):** cada teste roda entre `BEGIN` e `ROLLBACK`. Ele faz a mudança, mostra o resultado e desfaz tudo, então os dados voltam ao original.

- **Teste 14 (SET NULL):** apaga o Time Branco (time 2). Na tabela, Caio, Enzo e João Pedro ficam com `team_no` vazio, mas continuam na lista. Quem é do time 1 continua com `1`.
- **Teste 15 (CASCADE):** apaga a pelada 3, que não tem pagamento. A contagem `inscricoes_da_pelada_3` dá `0`: as inscrições foram apagadas junto.
- **Teste 16 (lista de espera):** Felipe passa para `cancelled` e Henrique, que estava `waiting`, passa para `confirmed`. A pelada continua com 6 confirmados, e o trigger deixou porque abriu uma vaga.

**O que falar** (role a saída e comente só estes):
> "Cada teste mostra o que tentamos e a linha ERROR é o banco recusando. A mensagem já diz qual regra foi."
>
> - "Teste 1, preço negativo: barrado pelo CHECK `ck_game_price`."
> - "Teste 4, link repetido: barrado pelo UNIQUE `uq_game_share_code`."
> - "Teste 8, sétima pessoa numa pelada de 6 vagas: barrada pelo trigger, 'Pelada 1 lotada'."
> - "Teste 13, apagar uma pelada que já tem pagamento: barrado pelo RESTRICT. Pelada paga só pode ser cancelada."
>
> "Os três últimos devem funcionar. No 14, apagar um time deixa os jogadores sem time, que é o SET NULL. No 15, apagar uma pelada sem pagamento leva as inscrições junto, que é o CASCADE: a contagem dá zero. No 16, o Felipe desiste e o Henrique sai da espera e é confirmado."

Feche com:
> "Quem recusou tudo isso foi o PostgreSQL, não o app."

Depois: `docker stop pg-aula`.
