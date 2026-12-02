# Explicação linha a linha

## Comandos Docker

O Docker roda um PostgreSQL 16 isolado, sem instalar nada no computador. Rode tudo a partir da pasta raiz do projeto.

### 1. Subir o banco

```bash
docker run -d --rm --name pg-aula -e POSTGRES_PASSWORD=x -v "$PWD/banco-de-dados":/sql:ro postgres:16-alpine
```

| Parte | O que faz |
|---|---|
| `docker run` | Cria e inicia um contêiner a partir de uma imagem. |
| `-d` | Roda em segundo plano e devolve o terminal. |
| `--rm` | Apaga o contêiner quando ele parar. |
| `--name pg-aula` | Dá o nome `pg-aula`, usado nos próximos comandos. |
| `-e POSTGRES_PASSWORD=x` | Variável de ambiente obrigatória da imagem: a senha do usuário `postgres`. |
| `-v "$PWD/banco-de-dados":/sql:ro` | Liga a pasta `banco-de-dados` do computador à pasta `/sql` do contêiner. `$PWD` é a pasta atual; `ro` é somente leitura. |
| `postgres:16-alpine` | Imagem oficial do PostgreSQL 16, versão Alpine (menor). |

### 2. Rodar um script

```bash
docker exec pg-aula psql -U postgres -v ON_ERROR_STOP=1 -f /sql/ddl.sql
```

| Parte | O que faz |
|---|---|
| `docker exec pg-aula` | Executa um comando dentro do contêiner que já está rodando. |
| `psql` | Cliente de linha de comando do PostgreSQL. |
| `-U postgres` | Conecta como o usuário `postgres`. |
| `-v ON_ERROR_STOP=1` | Para no primeiro erro. Se terminou, rodou tudo sem falha. |
| `-f /sql/ddl.sql` | Executa o arquivo, lido da pasta ligada no passo 1. |

O `seed_dml.sql` roda igual. O `demo_violacoes.sql` roda **sem** `ON_ERROR_STOP`, porque os erros são esperados.

### 3. Listar as tabelas

```bash
docker exec pg-aula psql -U postgres -c "SET search_path TO pelada" -c "\dt"
```

`-c` executa um comando direto. O primeiro aponta para o schema `pelada`; o segundo, `\dt`, lista as tabelas dele.

### 4. Entrar no banco para digitar SQL

```bash
docker exec -it pg-aula psql -U postgres
```

`-it` abre um terminal interativo. Dentro, rode `SET search_path TO pelada;` e digite o SQL. Para sair: `\q`.

### 5. Desligar

```bash
docker stop pg-aula
```

Para o contêiner. Por causa do `--rm`, ele é apagado junto com os dados.

## ddl.sql

### Início

| Linha | O que faz |
|---|---|
| `DROP SCHEMA IF EXISTS pelada CASCADE;` | Apaga o schema `pelada` e tudo dentro dele, se existir, para o script poder rodar de novo. Na primeira vez aparece um NOTICE dizendo que não existia: é normal. |
| `CREATE SCHEMA pelada;` | Cria o schema, uma "pasta" de tabelas dentro do banco. |
| `SET search_path TO pelada;` | Os comandos seguintes usam esse schema sem escrever `pelada.` antes de cada tabela. |

### app_user

| Linha | O que faz |
|---|---|
| `CREATE TABLE app_user` | Tabela do organizador. Seria `user`, mas é palavra reservada no PostgreSQL. |
| `user_id INT GENERATED ALWAYS AS IDENTITY` | Inteiro com auto-incremento: o banco gera 1, 2, 3… |
| `full_name VARCHAR(100) NOT NULL` | Texto de até 100 caracteres, obrigatório. |
| `email VARCHAR(254) NOT NULL` | 254 é o tamanho máximo de um e-mail. Obrigatório. |
| `is_verified BOOLEAN NOT NULL DEFAULT FALSE` | Se o e-mail foi confirmado. Começa como falso. |
| `created_at TIMESTAMPTZ NOT NULL DEFAULT now()` | Data e hora com fuso. Se não informado, recebe o momento atual. |
| `CONSTRAINT pk_app_user PRIMARY KEY (user_id)` | Chave primária simples, com nome. |
| `CONSTRAINT uq_app_user_email UNIQUE (email)` | Chave alternativa: não existem duas contas com o mesmo e-mail. |
| `CONSTRAINT ck_app_user_email CHECK (email LIKE '%_@_%._%')` | O e-mail precisa ter algo, @, algo, ponto, algo. No `LIKE`, `%` é qualquer sequência e `_` é um caractere. |

### password_credential (subtipo "login por senha")

| Linha | O que faz |
|---|---|
| `user_id INT NOT NULL` | Mesmo id do organizador. |
| `password_hash VARCHAR(255) NOT NULL` | O hash da senha, nunca a senha. |
| `PRIMARY KEY (user_id)` | A PK é a própria FK: relação **1:1**, cada conta tem no máximo uma senha. |
| `FOREIGN KEY (user_id) REFERENCES app_user (user_id)` | O id precisa existir em `app_user`. |
| `ON DELETE CASCADE` | Se a conta for apagada, a senha vai junto. |
| `CHECK (password_hash LIKE '$argon2%')` | Só aceita o formato do hash Argon2. Senha em texto puro é recusada. |

### google_credential (subtipo "login com Google")

Mesma estrutura 1:1 da senha. `google_sub` é o identificador da conta Google, e o `UNIQUE` impede que a mesma conta Google entre em dois organizadores. Como uma conta pode ter as duas credenciais, a especialização é **sobreposta**.

### sport

| Linha | O que faz |
|---|---|
| `sport_id INT GENERATED ALWAYS AS IDENTITY` | Chave com auto-incremento. |
| `name VARCHAR(40) NOT NULL` | Nome do esporte. |
| `players_per_team SMALLINT NOT NULL` | Inteiro pequeno: jogadores por time. |
| `UNIQUE (name)` | Não deixa cadastrar o mesmo esporte duas vezes. |
| `CHECK (players_per_team > 0)` | Pelo menos 1 jogador por time. |

### game (a pelada)

| Linha | O que faz |
|---|---|
| `game_id ... IDENTITY` | Chave com auto-incremento. |
| `organizer_id INT NOT NULL` | Quem organiza. |
| `sport_id INT NOT NULL` | Qual esporte. |
| `name`, `location` | Nome e local, obrigatórios. |
| `starts_at TIMESTAMPTZ NOT NULL` | Início, obrigatório. |
| `ends_at TIMESTAMPTZ` | Fim, opcional (sem `NOT NULL`). |
| `max_players SMALLINT NOT NULL` | Número de vagas. |
| `price NUMERIC(8,2) NOT NULL DEFAULT 0` | Preço exato, até 999.999,99. Sem valor, é 0 (pelada grátis). |
| `status VARCHAR(10) NOT NULL DEFAULT 'open'` | Estado da pelada. Começa aberta. |
| `share_code CHAR(8) NOT NULL` | Código do link público, sempre com 8 caracteres. |
| `fk_game_app_user ... ON DELETE RESTRICT` | Liga ao organizador (1:N). Não deixa apagar organizador que tem peladas. |
| `fk_game_sport ... ON DELETE RESTRICT` | Liga ao esporte (1:N). Não deixa apagar esporte em uso. |
| `UNIQUE (share_code)` | Chave alternativa: dois links nunca são iguais. |
| `CHECK (price >= 0)` | Preço não negativo. |
| `CHECK (max_players BETWEEN 2 AND 100)` | De 2 a 100 vagas. |
| `CHECK (status IN ('open', 'cancelled', 'finished'))` | Só os três estados. |
| `CHECK (ends_at > starts_at)` | O fim vem depois do início. Com `ends_at` vazio o CHECK não bloqueia. |

### team (entidade fraca de game)

| Linha | O que faz |
|---|---|
| `game_id INT NOT NULL` | De qual pelada é o time. |
| `team_no SMALLINT NOT NULL` | Número do time dentro da pelada. |
| `name VARCHAR(30) NOT NULL` | Nome do time. |
| `PRIMARY KEY (game_id, team_no)` | PK **composta**: o `team_no` sozinho não identifica o time. |
| `FOREIGN KEY (game_id) ... ON DELETE CASCADE` | Apagou a pelada, apagou os times. |
| `UNIQUE (game_id, name)` | Dois times da mesma pelada não têm o mesmo nome. |

### game_participant (inscrição, entidade fraca de game)

| Linha | O que faz |
|---|---|
| `game_id INT NOT NULL` | Em qual pelada. |
| `participant_no SMALLINT NOT NULL` | Número da inscrição dentro da pelada. |
| `guest_name VARCHAR(60) NOT NULL` | Nome digitado. Pode repetir. |
| `guest_token_hash CHAR(64) NOT NULL` | Hash SHA-256 do código guardado no celular. Identifica o convidado, que não tem conta. |
| `status VARCHAR(10) NOT NULL` | Confirmado, na espera ou cancelado. |
| `team_no SMALLINT` | Time em que joga. Opcional. |
| `joined_at ... DEFAULT now()` | Quando se inscreveu. Define a ordem da espera. |
| `PRIMARY KEY (game_id, participant_no)` | PK composta da entidade fraca. |
| `fk_game_participant_game ... CASCADE` | Liga à pelada (1:N). Apagou a pelada, apagou as inscrições. |
| `fk_game_participant_team FOREIGN KEY (game_id, team_no)` | FK composta: o jogador só entra num time da **mesma** pelada. |
| `ON DELETE SET NULL (team_no)` | Se o time for apagado, só `team_no` vira vazio; o jogador continua inscrito. |
| `UNIQUE (guest_token_hash)` | Cada código de celular é uma única inscrição. |
| `CHECK (status IN (...))` | Só os três estados. |
| `CHECK (team_no IS NULL OR status = 'confirmed')` | Ou está sem time, ou está confirmado. Quem está na espera não entra em time. |

### payment (1:1 com a inscrição)

| Linha | O que faz |
|---|---|
| `game_id`, `participant_no` | Qual inscrição pagou. |
| `amount NUMERIC(8,2) NOT NULL` | Valor exato. |
| `method ... DEFAULT 'simulated'` | Forma de pagamento. |
| `paid_at ... DEFAULT now()` | Quando pagou. |
| `PRIMARY KEY (game_id, participant_no)` | PK igual à FK: relação **1:1**. |
| `FOREIGN KEY ... ON DELETE RESTRICT` | Não deixa apagar inscrição que pagou. Por isso uma pelada com pagamento não pode ser apagada, só cancelada. |
| `CHECK (amount > 0)` | Valor positivo. |
| `CHECK (method IN ('simulated', 'pix'))` | Só esses dois métodos. |

### position

Lista de posições. `code CHAR(3)` é a sigla (GOL, ZAG, ATA) e o `UNIQUE` impede sigla repetida.

### participant_position (N:M)

| Linha | O que faz |
|---|---|
| `game_id`, `participant_no` | Qual inscrição. |
| `position_id` | Qual posição prefere. |
| `PRIMARY KEY (game_id, participant_no, position_id)` | PK composta pelas duas FKs: impede repetir a mesma posição para a mesma pessoa. |
| `fk_..._participant ... CASCADE` | A preferência some com a inscrição. |
| `fk_..._position ... RESTRICT` | Não deixa apagar posição que alguém prefere. |

### Trigger de lotação

Um CHECK só enxerga a própria linha. Para saber se a pelada lotou é preciso contar as outras inscrições, então a regra fica numa função chamada por um trigger.

| Linha | O que faz |
|---|---|
| `CREATE FUNCTION fn_check_capacity() RETURNS trigger` | Função feita para ser chamada por trigger. |
| `LANGUAGE plpgsql AS $$ ... $$` | Escrita em PL/pgSQL. O `$$` marca início e fim do corpo. |
| `DECLARE v_status, v_max, v_count` | Variáveis: status da pelada, limite de vagas, contagem de confirmados. |
| `SELECT status, max_players INTO ... WHERE game_id = NEW.game_id` | Lê a pelada da inscrição. `NEW` é a linha sendo gravada. |
| `FOR UPDATE` | Trava a linha da pelada até o fim da transação: duas inscrições simultâneas não furam o limite. |
| `IF TG_OP = 'INSERT' AND v_status <> 'open'` | `TG_OP` diz se é INSERT ou UPDATE. Inscrição nova em pelada não aberta… |
| `RAISE EXCEPTION 'Pelada % não está aberta (%)'` | …gera erro e cancela a gravação. Cada `%` vira um valor. |
| `IF NEW.status = 'confirmed'` | Só confere vagas se a pessoa entra como confirmada. |
| `SELECT count(*) ... AND participant_no <> NEW.participant_no` | Conta os confirmados da pelada, sem contar a própria pessoa (importa no UPDATE). |
| `IF v_count >= v_max THEN RAISE EXCEPTION 'Pelada % lotada ...'` | Se já está cheia, recusa. |
| `RETURN NEW;` | Passou nas regras: o banco grava a linha. |
| `CREATE TRIGGER trg_check_capacity BEFORE INSERT OR UPDATE OF status ON game_participant` | Dispara antes de inserir uma inscrição ou mudar o status dela… |
| `FOR EACH ROW EXECUTE FUNCTION fn_check_capacity();` | …uma vez por linha, chamando a função. |

## seed_dml.sql

A ordem importa: primeiro as tabelas sem FK, depois as que dependem delas.

| Comando | O que faz | Linhas |
|---|---|---|
| `SET search_path TO pelada;` | Usa o schema do DDL. | — |
| `INSERT INTO app_user ...` | 4 organizadores. `user_id` e `created_at` vêm do IDENTITY e do DEFAULT. | 4 |
| `INSERT INTO password_credential ...` | Senha (hash Argon2 fictício) para os organizadores 1, 2 e 3. | 3 |
| `INSERT INTO google_credential ...` | Google para 2, 3 e 4. Os 2 e 3 têm as duas formas (sobreposta). | 3 |
| `INSERT INTO sport ...` | Futebol society, futsal, futebol de campo. | 3 |
| `INSERT INTO position ...` | GOL, ZAG, ATA. | 3 |
| `INSERT INTO game ...` | 3 peladas. `now() + interval '2 days'` deixa as datas coerentes no dia em que rodar. A 3 é no passado e grátis. `status` vem do DEFAULT `open`. | 3 |
| `INSERT INTO team ...` | 2 times na pelada 1 e 1 na pelada 3. | 3 |
| `INSERT INTO game_participant ...` | Pelada 1 (6 vagas): 6 confirmados e 1 na espera. `encode(sha256('t11'), 'hex')` gera um hash de 64 caracteres para simular o token. | 11 |
| `UPDATE game SET status = 'finished' WHERE game_id = 3;` | Encerra a pelada 3 depois das inscrições, porque o trigger só aceita inscrição em pelada aberta. | — |
| `INSERT INTO payment ...` | 2 pagamentos na pelada 1 e 1 na pelada 2, no valor do preço. | 3 |
| `INSERT INTO participant_position ...` | Posições preferidas de 3 inscrições. | 3 |
| `SELECT ... count(*) FILTER (WHERE ...) ... GROUP BY` | Conferência: confirmados e espera por pelada. A pelada 1 aparece com 6 e 1. | — |

## demo_violacoes.sql

`SET search_path TO pelada;` usa o schema, e `\set ECHO queries` faz o psql mostrar cada comando antes do erro. Cada um dos 13 comandos **deve falhar**:

| Nº | O que tenta | Quem barra |
|---|---|---|
| 1 | Pelada com preço -5 | `ck_game_price` |
| 2 | Pelada que termina antes de começar | `ck_game_dates` |
| 3 | Status "adiada" | `ck_game_status` |
| 4 | Link `q7k2m9xa` repetido | `uq_game_share_code` |
| 5 | E-mail já usado | `uq_app_user_email` |
| 6 | Senha "senha123" sem hash | `ck_password_credential_argon2` |
| 7 | Organizador 999, que não existe | `fk_game_app_user` |
| 8 | 7ª pessoa confirmada numa pelada de 6 vagas | trigger: "Pelada 1 lotada (6 de 6 vagas)" |
| 9 | Inscrição na pelada 3, encerrada | trigger: "Pelada 3 não está aberta (finished)" |
| 10 | Quem está na espera num time | `ck_game_participant_team` |
| 11 | Mesma posição duas vezes | `pk_participant_position` |
| 12 | Apagar organizador que tem pelada | `fk_game_app_user` (RESTRICT) |
| 13 | Apagar pelada que tem pagamento | `fk_payment_game_participant` (RESTRICT) |

No fim, 3 casos que **devem funcionar**, cada um entre `BEGIN;` e `ROLLBACK;` (abre uma transação e desfaz tudo no fim, para os dados voltarem ao original):

| Caso | O que mostra |
|---|---|
| SET NULL | Apagar o Time Branco deixa os jogadores dele com `team_no` vazio, ainda inscritos. |
| CASCADE | Apagar a pelada 3, sem pagamento, leva junto inscrições e time: a contagem dá 0. |
| Promoção da espera | Felipe cancela e Henrique é confirmado; o trigger permite porque uma vaga abriu. |
