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

**O que aparece:** cada comando seguido de uma linha `ERROR` com o nome da regra que barrou. No fim, três tabelas de resultado.

**O que falar** (role a saída e comente só estes):
> "Cada linha ERROR é o banco recusando um dado inválido, e a mensagem já diz qual regra foi."
>
> - "Preço negativo: barrado pelo CHECK `ck_game_price`."
> - "Link repetido: barrado pelo UNIQUE `uq_game_share_code`."
> - "Sétima pessoa numa pelada de 6 vagas: barrada pelo trigger, 'Pelada 1 lotada'."
> - "Apagar uma pelada que já tem pagamento: barrado pelo RESTRICT. Pelada paga só pode ser cancelada."
>
> "E o que é válido funciona. Apagar um time deixa os jogadores sem time, que é o SET NULL. Apagar uma pelada sem pagamento leva as inscrições junto, que é o CASCADE. E quando o Felipe desiste, o Henrique sai da espera e é confirmado."

Feche com:
> "Quem recusou tudo isso foi o PostgreSQL, não o app."

Depois: `docker stop pg-aula`.
