SET search_path TO pelada;
\set ECHO queries

-- 1
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, price, share_code)
VALUES (1, 1, 'Barata', 'Quadra X', now(), 10, -5, 'aaaa1111');
-- 2
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, ends_at, max_players, share_code)
VALUES (1, 1, 'Ao contrário', 'Quadra X', now(), now() - interval '1 hour', 10, 'aaaa2222');
-- 3
UPDATE game SET status = 'adiada' WHERE game_id = 2;
-- 4
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, share_code)
VALUES (2, 2, 'Copia', 'Quadra Y', now(), 10, 'q7k2m9xa');
-- 5
INSERT INTO app_user (full_name, email) VALUES ('Clone', 'rafael@example.com');
-- 6
INSERT INTO password_credential (user_id, password_hash) VALUES (4, 'senha123');
-- 7
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, share_code)
VALUES (999, 1, 'Fantasma', 'Quadra Z', now(), 10, 'zzzz9999');
-- 8
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (1, 8, 'Furão', encode(sha256('t18'), 'hex'), 'confirmed');
-- 9
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (3, 3, 'Atrasado', encode(sha256('t33'), 'hex'), 'confirmed');
-- 10
UPDATE game_participant SET team_no = 1 WHERE game_id = 1 AND participant_no = 7;
-- 11
INSERT INTO participant_position VALUES (1, 1, 1);
-- 12
DELETE FROM app_user WHERE user_id = 1;
-- 13
DELETE FROM game WHERE game_id = 1;

-- SET NULL
BEGIN;
DELETE FROM team WHERE game_id = 1 AND team_no = 2;
SELECT participant_no, guest_name, team_no FROM game_participant WHERE game_id = 1 ORDER BY 1;
ROLLBACK;

-- CASCADE
BEGIN;
DELETE FROM game WHERE game_id = 3;
SELECT count(*) AS inscricoes_da_pelada_3 FROM game_participant WHERE game_id = 3;
ROLLBACK;

-- Promoção da lista de espera
BEGIN;
UPDATE game_participant SET status = 'cancelled', team_no = NULL WHERE game_id = 1 AND participant_no = 5;
UPDATE game_participant SET status = 'confirmed' WHERE game_id = 1 AND participant_no = 7;
SELECT participant_no, guest_name, status FROM game_participant WHERE game_id = 1 ORDER BY 1;
ROLLBACK;
