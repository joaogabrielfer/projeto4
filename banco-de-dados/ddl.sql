-- =====================================================================
--  Pelada — Modelo Físico (DDL)
--  SGBD: PostgreSQL 16  (compatível com PostgreSQL 15+)
--
--  Convenções
--    * Tabelas no singular, snake_case, em inglês (mesmo idioma do código).
--      `user` é palavra reservada no PostgreSQL, por isso `app_user`.
--    * Chaves primárias substitutas inteiras com auto-incremento
--      (GENERATED ALWAYS AS IDENTITY); chaves naturais viram UNIQUE.
--    * Constraints sempre nomeadas:
--        pk_<tabela>, fk_<tabela>_<referência>, uq_<tabela>_<coluna>,
--        ck_<tabela>_<regra>
--    * Valores financeiros em NUMERIC(8,2); datas em TIMESTAMPTZ.
--
--  Execução:  psql -d <banco> -f ddl.sql
-- =====================================================================

BEGIN;

-- Recria o esquema do zero (idempotente para a apresentação ao vivo).
DROP SCHEMA IF EXISTS pelada CASCADE;
CREATE SCHEMA pelada;
SET search_path TO pelada;

-- ---------------------------------------------------------------------
-- 1. app_user — organizador com conta (supertipo da especialização de
--    autenticação). Convidados NÃO têm conta (regra do domínio).
-- ---------------------------------------------------------------------
CREATE TABLE app_user (
    user_id            BIGINT       GENERATED ALWAYS AS IDENTITY,
    full_name          VARCHAR(100) NOT NULL,
    email              VARCHAR(254) NOT NULL,
    email_verified_at  TIMESTAMPTZ,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT pk_app_user PRIMARY KEY (user_id),
    CONSTRAINT ck_app_user_full_name_not_blank CHECK (length(btrim(full_name)) > 0),
    CONSTRAINT ck_app_user_email_format
        CHECK (email ~* '^[^@[:space:]]+@[^@[:space:]]+\.[^@[:space:]]+$'),
    CONSTRAINT ck_app_user_email_lowercase CHECK (email = lower(email)),
    CONSTRAINT ck_app_user_verified_after_created
        CHECK (email_verified_at IS NULL OR email_verified_at >= created_at),
    -- Chave alternativa: um e-mail = uma conta. Como o e-mail é sempre
    -- gravado em minúsculas (CHECK acima), o UNIQUE simples já evita
    -- "Ana@x.com" e "ana@x.com" como contas diferentes.
    CONSTRAINT uq_app_user_email UNIQUE (email)
);

-- ---------------------------------------------------------------------
-- 2/3. Especialização do organizador por forma de autenticação
--      (generalização app_user -> password_credential | google_credential)
--      Mapeamento: uma tabela por subtipo, PK = FK para o supertipo (1:1).
--      Sobreposta: a mesma conta pode ter senha E Google.
-- ---------------------------------------------------------------------
CREATE TABLE password_credential (
    user_id        BIGINT       NOT NULL,
    password_hash  VARCHAR(255) NOT NULL,
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT pk_password_credential PRIMARY KEY (user_id),
    -- Credencial não existe sem a conta: apagar a conta apaga a senha.
    CONSTRAINT fk_password_credential_app_user
        FOREIGN KEY (user_id) REFERENCES app_user (user_id) ON DELETE CASCADE,
    -- Nunca guardamos senha em texto: só hash Argon2 (formato PHC).
    CONSTRAINT ck_password_credential_argon2 CHECK (password_hash LIKE '$argon2%')
);

CREATE TABLE google_credential (
    user_id      BIGINT       NOT NULL,
    google_sub   VARCHAR(255) NOT NULL,
    linked_at    TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT pk_google_credential PRIMARY KEY (user_id),
    CONSTRAINT fk_google_credential_app_user
        FOREIGN KEY (user_id) REFERENCES app_user (user_id) ON DELETE CASCADE,
    -- Uma conta Google só pode estar ligada a um organizador.
    CONSTRAINT uq_google_credential_google_sub UNIQUE (google_sub),
    CONSTRAINT ck_google_credential_sub_not_blank CHECK (length(btrim(google_sub)) > 0)
);

-- ---------------------------------------------------------------------
-- 4. sport — domínio de esportes (antes era texto livre em games.sport)
-- ---------------------------------------------------------------------
CREATE TABLE sport (
    sport_id          SMALLINT    GENERATED ALWAYS AS IDENTITY,
    name              VARCHAR(40) NOT NULL,
    players_per_team  SMALLINT    NOT NULL,

    CONSTRAINT pk_sport PRIMARY KEY (sport_id),
    CONSTRAINT uq_sport_name UNIQUE (name),
    CONSTRAINT ck_sport_players_per_team CHECK (players_per_team BETWEEN 1 AND 15)
);

-- ---------------------------------------------------------------------
-- 5. game — a pelada (evento). 1:N com app_user e 1:N com sport.
-- ---------------------------------------------------------------------
CREATE TABLE game (
    game_id           BIGINT        GENERATED ALWAYS AS IDENTITY,
    organizer_id      BIGINT        NOT NULL,
    sport_id          SMALLINT      NOT NULL,
    name              VARCHAR(80)   NOT NULL,
    description       TEXT,
    format            VARCHAR(40)   NOT NULL,
    starts_at         TIMESTAMPTZ   NOT NULL,
    ends_at           TIMESTAMPTZ,
    location_name     VARCHAR(120)  NOT NULL,
    location_address  VARCHAR(255),
    max_players       SMALLINT      NOT NULL,
    price             NUMERIC(8,2)  NOT NULL DEFAULT 0,
    status            VARCHAR(10)   NOT NULL DEFAULT 'open',
    share_code        CHAR(8)       NOT NULL,
    created_at        TIMESTAMPTZ   NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ   NOT NULL DEFAULT now(),

    CONSTRAINT pk_game PRIMARY KEY (game_id),
    -- RESTRICT: não se apaga um organizador que tem peladas; o histórico
    -- de jogos e de pagamentos precisa continuar consistente.
    CONSTRAINT fk_game_app_user
        FOREIGN KEY (organizer_id) REFERENCES app_user (user_id) ON DELETE RESTRICT,
    CONSTRAINT fk_game_sport
        FOREIGN KEY (sport_id) REFERENCES sport (sport_id) ON DELETE RESTRICT,
    -- Chave alternativa pública usada no link compartilhado (/g/<code>).
    CONSTRAINT uq_game_share_code UNIQUE (share_code),
    CONSTRAINT ck_game_share_code_format CHECK (share_code ~ '^[a-z0-9]{8}$'),
    CONSTRAINT ck_game_name_not_blank CHECK (length(btrim(name)) > 0),
    CONSTRAINT ck_game_location_not_blank CHECK (length(btrim(location_name)) > 0),
    CONSTRAINT ck_game_max_players CHECK (max_players BETWEEN 2 AND 100),
    CONSTRAINT ck_game_price_non_negative CHECK (price >= 0),
    CONSTRAINT ck_game_status CHECK (status IN ('open', 'cancelled', 'finished')),
    CONSTRAINT ck_game_end_after_start CHECK (ends_at IS NULL OR ends_at > starts_at),
    CONSTRAINT ck_game_updated_after_created CHECK (updated_at >= created_at)
);

CREATE INDEX ix_game_organizer_starts ON game (organizer_id, starts_at DESC);
CREATE INDEX ix_game_sport ON game (sport_id);

-- ---------------------------------------------------------------------
-- 6. team — times sorteados de uma pelada.
--    ENTIDADE FRACA de game: só existe dentro de uma pelada; PK composta
--    (game_id, team_no) com a chave da entidade forte.
-- ---------------------------------------------------------------------
CREATE TABLE team (
    game_id   BIGINT      NOT NULL,
    team_no   SMALLINT    NOT NULL,
    name      VARCHAR(30) NOT NULL,
    color     VARCHAR(20),

    CONSTRAINT pk_team PRIMARY KEY (game_id, team_no),
    CONSTRAINT fk_team_game
        FOREIGN KEY (game_id) REFERENCES game (game_id) ON DELETE CASCADE,
    CONSTRAINT uq_team_game_name UNIQUE (game_id, name),
    CONSTRAINT ck_team_no_positive CHECK (team_no BETWEEN 1 AND 20)
);

-- ---------------------------------------------------------------------
-- 7. game_participant — inscrição de um convidado numa pelada.
--    ENTIDADE FRACA de game: PK composta (game_id, participant_no).
--    O convidado é identificado pelo hash do token do aparelho, não pelo
--    nome (dois "João" podem coexistir).
-- ---------------------------------------------------------------------
CREATE TABLE game_participant (
    game_id           BIGINT       NOT NULL,
    participant_no    SMALLINT     NOT NULL,
    guest_name        VARCHAR(60)  NOT NULL,
    guest_token_hash  CHAR(64)     NOT NULL,
    status            VARCHAR(10)  NOT NULL,
    team_no           SMALLINT,
    joined_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    cancelled_at      TIMESTAMPTZ,
    updated_at        TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT pk_game_participant PRIMARY KEY (game_id, participant_no),
    -- CASCADE: inscrição não tem sentido sem a pelada (entidade fraca).
    CONSTRAINT fk_game_participant_game
        FOREIGN KEY (game_id) REFERENCES game (game_id) ON DELETE CASCADE,
    -- FK composta: o time precisa ser DA MESMA pelada (game_id compartilhado).
    -- SET NULL só na coluna team_no: se o time for desfeito, o jogador
    -- continua inscrito, apenas sem time (PostgreSQL 15+).
    CONSTRAINT fk_game_participant_team
        FOREIGN KEY (game_id, team_no) REFERENCES team (game_id, team_no)
        ON DELETE SET NULL (team_no),
    -- Só guardamos o SHA-256 (64 hex) do token, nunca o token em si.
    CONSTRAINT uq_game_participant_token UNIQUE (guest_token_hash),
    CONSTRAINT ck_game_participant_token_hex CHECK (guest_token_hash ~ '^[0-9a-f]{64}$'),
    CONSTRAINT ck_game_participant_name_not_blank CHECK (length(btrim(guest_name)) > 0),
    CONSTRAINT ck_game_participant_no_positive CHECK (participant_no > 0),
    CONSTRAINT ck_game_participant_status
        CHECK (status IN ('confirmed', 'waiting', 'cancelled')),
    -- cancelled_at preenchido se, e somente se, a inscrição foi cancelada.
    CONSTRAINT ck_game_participant_cancelled_at
        CHECK ((status = 'cancelled') = (cancelled_at IS NOT NULL)),
    -- Só quem está confirmado pode estar escalado num time.
    CONSTRAINT ck_game_participant_team_only_confirmed
        CHECK (team_no IS NULL OR status = 'confirmed'),
    CONSTRAINT ck_game_participant_dates
        CHECK (updated_at >= joined_at AND (cancelled_at IS NULL OR cancelled_at >= joined_at))
);

-- Ordem da lista de espera = joined_at, participant_no (regra de negócio).
CREATE INDEX ix_game_participant_queue
    ON game_participant (game_id, status, joined_at, participant_no);

-- ---------------------------------------------------------------------
-- 8. payment — pagamento de uma inscrição. Relacionamento 1:1 com
--    game_participant (PK = FK). Hoje 'simulated'; preparado para PIX
--    com confirmação pelo organizador.
-- ---------------------------------------------------------------------
CREATE TABLE payment (
    game_id         BIGINT        NOT NULL,
    participant_no  SMALLINT      NOT NULL,
    amount          NUMERIC(8,2)  NOT NULL,
    method          VARCHAR(10)   NOT NULL DEFAULT 'simulated',
    status          VARCHAR(12)   NOT NULL DEFAULT 'pending',
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT now(),
    confirmed_at    TIMESTAMPTZ,

    CONSTRAINT pk_payment PRIMARY KEY (game_id, participant_no),
    -- RESTRICT: registro financeiro não pode sumir. Uma pelada que já
    -- recebeu pagamento não pode ser apagada — só cancelada (status).
    CONSTRAINT fk_payment_game_participant
        FOREIGN KEY (game_id, participant_no)
        REFERENCES game_participant (game_id, participant_no) ON DELETE RESTRICT,
    CONSTRAINT ck_payment_amount_positive CHECK (amount > 0),
    CONSTRAINT ck_payment_method CHECK (method IN ('simulated', 'pix')),
    CONSTRAINT ck_payment_status CHECK (status IN ('pending', 'confirmed', 'refunded')),
    -- confirmed_at existe se, e somente se, o pagamento não está pendente.
    CONSTRAINT ck_payment_confirmed_at
        CHECK ((status = 'pending') = (confirmed_at IS NULL)),
    CONSTRAINT ck_payment_confirmed_after_created
        CHECK (confirmed_at IS NULL OR confirmed_at >= created_at)
);

-- ---------------------------------------------------------------------
-- 9. position — domínio de posições (goleiro, zagueiro, ...)
-- ---------------------------------------------------------------------
CREATE TABLE position (
    position_id  SMALLINT    GENERATED ALWAYS AS IDENTITY,
    code         VARCHAR(3)  NOT NULL,
    name         VARCHAR(30) NOT NULL,

    CONSTRAINT pk_position PRIMARY KEY (position_id),
    CONSTRAINT uq_position_code UNIQUE (code),
    CONSTRAINT uq_position_name UNIQUE (name),
    CONSTRAINT ck_position_code_format CHECK (code ~ '^[A-Z]{2,3}$')
);

-- ---------------------------------------------------------------------
-- 10. participant_position — N:M entre inscrição e posição preferida.
--     PK composta pelas duas FKs impede a mesma posição duas vezes.
-- ---------------------------------------------------------------------
CREATE TABLE participant_position (
    game_id         BIGINT    NOT NULL,
    participant_no  SMALLINT  NOT NULL,
    position_id     SMALLINT  NOT NULL,
    preference      SMALLINT  NOT NULL DEFAULT 1,

    CONSTRAINT pk_participant_position PRIMARY KEY (game_id, participant_no, position_id),
    CONSTRAINT fk_participant_position_game_participant
        FOREIGN KEY (game_id, participant_no)
        REFERENCES game_participant (game_id, participant_no) ON DELETE CASCADE,
    -- RESTRICT: não se remove uma posição que ainda é preferida por alguém.
    CONSTRAINT fk_participant_position_position
        FOREIGN KEY (position_id) REFERENCES position (position_id) ON DELETE RESTRICT,
    CONSTRAINT ck_participant_position_preference CHECK (preference BETWEEN 1 AND 3),
    -- Não pode haver duas posições como "1ª opção" do mesmo jogador.
    CONSTRAINT uq_participant_position_preference
        UNIQUE (game_id, participant_no, preference)
);

CREATE INDEX ix_participant_position_position ON participant_position (position_id);

-- =====================================================================
--  Regras que envolvem MAIS DE UMA LINHA/TABELA (CHECK não alcança):
--  implementadas com triggers, para que o próprio banco recuse a
--  violação mesmo se a aplicação falhar.
-- =====================================================================

-- R1. Capacidade e estado: só entra em pelada 'open', e o número de
--     'confirmed' nunca passa de max_players. O FOR UPDATE trava a linha
--     da pelada, então duas inscrições simultâneas não furam o limite.
CREATE FUNCTION fn_game_participant_rules() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    v_game       game%ROWTYPE;
    v_confirmed  INT;
BEGIN
    SELECT * INTO v_game FROM game WHERE game_id = NEW.game_id FOR UPDATE;

    IF TG_OP = 'INSERT' AND v_game.status <> 'open' THEN
        RAISE EXCEPTION 'Pelada % está "%" e não aceita inscrições', NEW.game_id, v_game.status
            USING ERRCODE = 'check_violation';
    END IF;

    IF NEW.status = 'confirmed' AND (TG_OP = 'INSERT' OR OLD.status <> 'confirmed') THEN
        SELECT count(*) INTO v_confirmed
          FROM game_participant
         WHERE game_id = NEW.game_id AND status = 'confirmed';
        IF v_confirmed >= v_game.max_players THEN
            RAISE EXCEPTION 'Pelada % lotada (% de % vagas): entre na lista de espera',
                NEW.game_id, v_confirmed, v_game.max_players
                USING ERRCODE = 'check_violation';
        END IF;
    END IF;

    RETURN NEW;
END $$;

CREATE TRIGGER trg_game_participant_rules
    BEFORE INSERT OR UPDATE OF status ON game_participant
    FOR EACH ROW EXECUTE FUNCTION fn_game_participant_rules();

-- R2. Não é permitido reduzir max_players abaixo dos confirmados.
CREATE FUNCTION fn_game_capacity_rules() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    v_confirmed INT;
BEGIN
    SELECT count(*) INTO v_confirmed
      FROM game_participant
     WHERE game_id = NEW.game_id AND status = 'confirmed';
    IF NEW.max_players < v_confirmed THEN
        RAISE EXCEPTION 'max_players (%) menor que os % confirmados', NEW.max_players, v_confirmed
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END $$;

CREATE TRIGGER trg_game_capacity_rules
    BEFORE UPDATE OF max_players ON game
    FOR EACH ROW EXECUTE FUNCTION fn_game_capacity_rules();

-- R3. Pagamento: só de inscrição confirmada, em pelada paga, e no valor
--     exato cobrado pela pelada.
CREATE FUNCTION fn_payment_rules() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    v_status  VARCHAR(10);
    v_price   NUMERIC(8,2);
BEGIN
    SELECT gp.status, g.price INTO v_status, v_price
      FROM game_participant gp
      JOIN game g ON g.game_id = gp.game_id
     WHERE gp.game_id = NEW.game_id AND gp.participant_no = NEW.participant_no;

    IF v_status <> 'confirmed' THEN
        RAISE EXCEPTION 'Só participantes confirmados podem pagar (status atual: %)', v_status
            USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.amount <> v_price THEN
        RAISE EXCEPTION 'Valor % diferente do preço da pelada (%)', NEW.amount, v_price
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END $$;

CREATE TRIGGER trg_payment_rules
    BEFORE INSERT ON payment
    FOR EACH ROW EXECUTE FUNCTION fn_payment_rules();

-- =====================================================================
--  Visão de apoio: resumo de vagas e dinheiro por pelada (painel).
-- =====================================================================
CREATE VIEW v_game_summary AS
SELECT g.game_id,
       g.name,
       g.status,
       g.max_players,
       count(*) FILTER (WHERE gp.status = 'confirmed')                     AS confirmed,
       count(*) FILTER (WHERE gp.status = 'waiting')                       AS waiting,
       g.max_players - count(*) FILTER (WHERE gp.status = 'confirmed')     AS open_spots,
       count(p.*) FILTER (WHERE p.status = 'confirmed')                    AS paid,
       COALESCE(sum(p.amount) FILTER (WHERE p.status = 'confirmed'), 0)    AS received
  FROM game g
  LEFT JOIN game_participant gp ON gp.game_id = g.game_id
  LEFT JOIN payment p ON p.game_id = gp.game_id AND p.participant_no = gp.participant_no
 GROUP BY g.game_id;

COMMIT;
