-- =====================================================================
--  Pelada — Demonstração ao vivo: o banco recusando dados inválidos
--  Executar depois de ddl.sql + seed_dml.sql:
--      psql -d <banco> -f demo_violacoes.sql
--  Cada comando abaixo DEVE falhar; a mensagem mostra qual constraint barrou.
--  (sem ON_ERROR_STOP, o psql segue para o próximo comando)
-- =====================================================================
SET search_path TO pelada;
\set ECHO queries

-- 1) CHECK de domínio: preço negativo
INSERT INTO game (organizer_id, sport_id, name, format, starts_at, location_name, max_players, price, share_code)
VALUES (1, 1, 'Pelada barata', '5x5', now() + interval '1 day', 'Quadra X', 10, -5.00, 'abcd1234');
--   -> ck_game_price_non_negative

-- 2) CHECK de intervalo de datas: termina antes de começar
INSERT INTO game (organizer_id, sport_id, name, format, starts_at, ends_at, location_name, max_players, share_code)
VALUES (1, 1, 'Viagem no tempo', '5x5', now() + interval '1 day', now(), 'Quadra X', 10, 'abcd1235');
--   -> ck_game_end_after_start

-- 3) CHECK de estado: status fora da lista
UPDATE game SET status = 'adiada' WHERE game_id = 2;
--   -> ck_game_status

-- 4) UNIQUE (chave alternativa): link compartilhado repetido
INSERT INTO game (organizer_id, sport_id, name, format, starts_at, location_name, max_players, share_code)
VALUES (2, 2, 'Outra pelada', '5x5', now() + interval '3 days', 'Quadra Y', 10, 'q7k2m9xa');
--   -> uq_game_share_code

-- 5) UNIQUE: e-mail de organizador duplicado
INSERT INTO app_user (full_name, email) VALUES ('Rafael Clone', 'rafael.monteiro@example.com');
--   -> uq_app_user_email

-- 6) CHECK: senha em texto puro em vez de hash Argon2
INSERT INTO password_credential (user_id, password_hash) VALUES (4, 'senha123');
--   -> ck_password_credential_argon2

-- 7) FK: pelada de um organizador que não existe
INSERT INTO game (organizer_id, sport_id, name, format, starts_at, location_name, max_players, share_code)
VALUES (999, 1, 'Fantasma', '5x5', now() + interval '1 day', 'Quadra Z', 10, 'zzzz9999');
--   -> fk_game_app_user

-- 8) Regra de capacidade (trigger): pelada 1 está lotada (6/6)
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (1, 9, 'Furão', encode(sha256('tok-1-9'::bytea), 'hex'), 'confirmed');
--   -> "Pelada 1 lotada (6 de 6 vagas)"

-- 9) Regra de estado (trigger): pelada encerrada não aceita inscrição
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (3, 5, 'Atrasado', encode(sha256('tok-3-5'::bytea), 'hex'), 'confirmed');
--   -> "Pelada 3 está finished"

-- 10) Trigger: reduzir vagas abaixo dos confirmados
UPDATE game SET max_players = 4 WHERE game_id = 1;
--   -> "max_players (4) menor que os 6 confirmados"

-- 11) CHECK entre colunas: quem está na espera não pode estar num time
UPDATE game_participant SET team_no = 1 WHERE game_id = 1 AND participant_no = 8;
--   -> ck_game_participant_team_only_confirmed

-- 12) Trigger: pagamento de quem está na lista de espera
INSERT INTO payment (game_id, participant_no, amount, status, confirmed_at)
VALUES (1, 8, 15.00, 'confirmed', now());
--   -> "Só participantes confirmados podem pagar"

-- 13) Trigger: pagamento com valor diferente do preço
INSERT INTO payment (game_id, participant_no, amount, status, confirmed_at)
VALUES (1, 5, 10.00, 'confirmed', now());
--   -> "Valor 10.00 diferente do preço da pelada (15.00)"

-- 14) PK composta (N:M): mesma posição duas vezes para o mesmo jogador
INSERT INTO participant_position (game_id, participant_no, position_id, preference) VALUES (1, 1, 1, 2);
--   -> pk_participant_position

-- 15) ON DELETE RESTRICT: apagar organizador que tem peladas
DELETE FROM app_user WHERE user_id = 1;
--   -> fk_game_app_user (RESTRICT)

-- 16) RESTRICT em cascata: pelada com pagamento não pode ser apagada
DELETE FROM game WHERE game_id = 1;
--   -> fk_payment_game_participant (registro financeiro protegido)

-- =====================================================================
--  E o que DEVE funcionar (políticas CASCADE / SET NULL)
-- =====================================================================

-- SET NULL (team_no): desfazer o Time Branco não tira ninguém da pelada
BEGIN;
DELETE FROM team WHERE game_id = 1 AND team_no = 2;
SELECT participant_no, guest_name, status, team_no
  FROM game_participant WHERE game_id = 1 ORDER BY participant_no;
ROLLBACK;

-- CASCADE: apagar uma pelada SEM pagamentos leva junto inscrições e times
BEGIN;
DELETE FROM game WHERE game_id = 3;
SELECT count(*) AS inscricoes_restantes_da_pelada_3 FROM game_participant WHERE game_id = 3;
ROLLBACK;

-- Promoção da lista de espera: alguém desiste, o 1º da fila sobe
BEGIN;
UPDATE game_participant SET status = 'cancelled', team_no = NULL, cancelled_at = now(), updated_at = now()
 WHERE game_id = 1 AND participant_no = 5;
UPDATE game_participant SET status = 'confirmed', updated_at = now()
 WHERE (game_id, participant_no) = (
       SELECT game_id, participant_no FROM game_participant
        WHERE game_id = 1 AND status = 'waiting'
        ORDER BY joined_at, participant_no LIMIT 1);
SELECT * FROM v_game_summary WHERE game_id = 1;
ROLLBACK;
