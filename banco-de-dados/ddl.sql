-- SGBD: PostgreSQL 16
DROP SCHEMA IF EXISTS pelada CASCADE;
CREATE SCHEMA pelada;
SET search_path TO pelada;

CREATE TABLE app_user (
    user_id     INT GENERATED ALWAYS AS IDENTITY,
    full_name   VARCHAR(100) NOT NULL,
    email       VARCHAR(254) NOT NULL,
    is_verified BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    CONSTRAINT pk_app_user PRIMARY KEY (user_id),
    CONSTRAINT uq_app_user_email UNIQUE (email),
    CONSTRAINT ck_app_user_email CHECK (email LIKE '%_@_%._%')
);

CREATE TABLE password_credential (
    user_id       INT          NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    CONSTRAINT pk_password_credential PRIMARY KEY (user_id),
    CONSTRAINT fk_password_credential_app_user FOREIGN KEY (user_id)
        REFERENCES app_user (user_id) ON DELETE CASCADE,
    CONSTRAINT ck_password_credential_argon2 CHECK (password_hash LIKE '$argon2%')
);

CREATE TABLE google_credential (
    user_id    INT          NOT NULL,
    google_sub VARCHAR(255) NOT NULL,
    CONSTRAINT pk_google_credential PRIMARY KEY (user_id),
    CONSTRAINT fk_google_credential_app_user FOREIGN KEY (user_id)
        REFERENCES app_user (user_id) ON DELETE CASCADE,
    CONSTRAINT uq_google_credential_sub UNIQUE (google_sub)
);

CREATE TABLE sport (
    sport_id         INT GENERATED ALWAYS AS IDENTITY,
    name             VARCHAR(40) NOT NULL,
    players_per_team SMALLINT    NOT NULL,
    CONSTRAINT pk_sport PRIMARY KEY (sport_id),
    CONSTRAINT uq_sport_name UNIQUE (name),
    CONSTRAINT ck_sport_players CHECK (players_per_team > 0)
);

CREATE TABLE game (
    game_id      INT GENERATED ALWAYS AS IDENTITY,
    organizer_id INT          NOT NULL,
    sport_id     INT          NOT NULL,
    name         VARCHAR(80)  NOT NULL,
    location     VARCHAR(120) NOT NULL,
    starts_at    TIMESTAMPTZ  NOT NULL,
    ends_at      TIMESTAMPTZ,
    max_players  SMALLINT     NOT NULL,
    price        NUMERIC(8,2) NOT NULL DEFAULT 0,
    status       VARCHAR(10)  NOT NULL DEFAULT 'open',
    share_code   CHAR(8)      NOT NULL,
    CONSTRAINT pk_game PRIMARY KEY (game_id),
    CONSTRAINT fk_game_app_user FOREIGN KEY (organizer_id)
        REFERENCES app_user (user_id) ON DELETE RESTRICT,
    CONSTRAINT fk_game_sport FOREIGN KEY (sport_id)
        REFERENCES sport (sport_id) ON DELETE RESTRICT,
    CONSTRAINT uq_game_share_code UNIQUE (share_code),
    CONSTRAINT ck_game_price CHECK (price >= 0),
    CONSTRAINT ck_game_max_players CHECK (max_players BETWEEN 2 AND 100),
    CONSTRAINT ck_game_status CHECK (status IN ('open', 'cancelled', 'finished')),
    CONSTRAINT ck_game_dates CHECK (ends_at > starts_at)
);

CREATE TABLE team (
    game_id INT         NOT NULL,
    team_no SMALLINT    NOT NULL,
    name    VARCHAR(30) NOT NULL,
    CONSTRAINT pk_team PRIMARY KEY (game_id, team_no),
    CONSTRAINT fk_team_game FOREIGN KEY (game_id)
        REFERENCES game (game_id) ON DELETE CASCADE,
    CONSTRAINT uq_team_name UNIQUE (game_id, name)
);

CREATE TABLE game_participant (
    game_id          INT         NOT NULL,
    participant_no   SMALLINT    NOT NULL,
    guest_name       VARCHAR(60) NOT NULL,
    guest_token_hash CHAR(64)    NOT NULL,
    status           VARCHAR(10) NOT NULL,
    team_no          SMALLINT,
    joined_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pk_game_participant PRIMARY KEY (game_id, participant_no),
    CONSTRAINT fk_game_participant_game FOREIGN KEY (game_id)
        REFERENCES game (game_id) ON DELETE CASCADE,
    CONSTRAINT fk_game_participant_team FOREIGN KEY (game_id, team_no)
        REFERENCES team (game_id, team_no) ON DELETE SET NULL (team_no),
    CONSTRAINT uq_game_participant_token UNIQUE (guest_token_hash),
    CONSTRAINT ck_game_participant_status CHECK (status IN ('confirmed', 'waiting', 'cancelled')),
    CONSTRAINT ck_game_participant_team CHECK (team_no IS NULL OR status = 'confirmed')
);

CREATE TABLE payment (
    game_id        INT          NOT NULL,
    participant_no SMALLINT     NOT NULL,
    amount         NUMERIC(8,2) NOT NULL,
    method         VARCHAR(10)  NOT NULL DEFAULT 'simulated',
    paid_at        TIMESTAMPTZ  NOT NULL DEFAULT now(),
    CONSTRAINT pk_payment PRIMARY KEY (game_id, participant_no),
    CONSTRAINT fk_payment_game_participant FOREIGN KEY (game_id, participant_no)
        REFERENCES game_participant (game_id, participant_no) ON DELETE RESTRICT,
    CONSTRAINT ck_payment_amount CHECK (amount > 0),
    CONSTRAINT ck_payment_method CHECK (method IN ('simulated', 'pix'))
);

CREATE TABLE position (
    position_id INT GENERATED ALWAYS AS IDENTITY,
    code        CHAR(3)     NOT NULL,
    name        VARCHAR(30) NOT NULL,
    CONSTRAINT pk_position PRIMARY KEY (position_id),
    CONSTRAINT uq_position_code UNIQUE (code)
);

CREATE TABLE participant_position (
    game_id        INT      NOT NULL,
    participant_no SMALLINT NOT NULL,
    position_id    INT      NOT NULL,
    CONSTRAINT pk_participant_position PRIMARY KEY (game_id, participant_no, position_id),
    CONSTRAINT fk_participant_position_participant FOREIGN KEY (game_id, participant_no)
        REFERENCES game_participant (game_id, participant_no) ON DELETE CASCADE,
    CONSTRAINT fk_participant_position_position FOREIGN KEY (position_id)
        REFERENCES position (position_id) ON DELETE RESTRICT
);

CREATE FUNCTION fn_check_capacity() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    v_status VARCHAR(10);
    v_max    SMALLINT;
    v_count  INT;
BEGIN
    SELECT status, max_players INTO v_status, v_max
      FROM game WHERE game_id = NEW.game_id FOR UPDATE;
    IF TG_OP = 'INSERT' AND v_status <> 'open' THEN
        RAISE EXCEPTION 'Pelada % não está aberta (%)', NEW.game_id, v_status;
    END IF;
    IF NEW.status = 'confirmed' THEN
        SELECT count(*) INTO v_count FROM game_participant
         WHERE game_id = NEW.game_id AND status = 'confirmed'
           AND participant_no <> NEW.participant_no;
        IF v_count >= v_max THEN
            RAISE EXCEPTION 'Pelada % lotada (% de % vagas)', NEW.game_id, v_count, v_max;
        END IF;
    END IF;
    RETURN NEW;
END $$;

CREATE TRIGGER trg_check_capacity
    BEFORE INSERT OR UPDATE OF status ON game_participant
    FOR EACH ROW EXECUTE FUNCTION fn_check_capacity();
