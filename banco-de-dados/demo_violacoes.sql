SET search_path TO pelada;
\set ECHO queries

\echo
\echo '>>> TESTE 1: preço negativo'
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, price, share_code)
VALUES (1, 1, 'Barata', 'Quadra X', now(), 10, -5, 'aaaa1111');

\echo
\echo '>>> TESTE 2: pelada que termina antes de começar'
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, ends_at, max_players, share_code)
VALUES (1, 1, 'Ao contrário', 'Quadra X', now(), now() - interval '1 hour', 10, 'aaaa2222');

\echo
\echo '>>> TESTE 3: status inválido'
UPDATE game SET status = 'adiada' WHERE game_id = 2;

\echo
\echo '>>> TESTE 4: link repetido'
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, share_code)
VALUES (2, 2, 'Copia', 'Quadra Y', now(), 10, 'q7k2m9xa');

\echo
\echo '>>> TESTE 5: e-mail repetido'
INSERT INTO app_user (full_name, email) VALUES ('Clone', 'rafael@example.com');

\echo
\echo '>>> TESTE 6: senha sem hash'
INSERT INTO password_credential (user_id, password_hash) VALUES (4, 'senha123');

\echo
\echo '>>> TESTE 7: organizador que não existe'
INSERT INTO game (organizer_id, sport_id, name, location, starts_at, max_players, share_code)
VALUES (999, 1, 'Fantasma', 'Quadra Z', now(), 10, 'zzzz9999');

\echo
\echo '>>> TESTE 8: pelada lotada (7ª pessoa em 6 vagas)'
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (1, 8, 'Furão', encode(sha256('t18'), 'hex'), 'confirmed');

\echo
\echo '>>> TESTE 9: inscrição em pelada encerrada'
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status)
VALUES (3, 3, 'Atrasado', encode(sha256('t33'), 'hex'), 'confirmed');

\echo
\echo '>>> TESTE 10: quem está na espera num time'
UPDATE game_participant SET team_no = 1 WHERE game_id = 1 AND participant_no = 7;

\echo
\echo '>>> TESTE 11: mesma posição duas vezes'
INSERT INTO participant_position VALUES (1, 1, 1);

\echo
\echo '>>> TESTE 12: apagar organizador que tem pelada'
DELETE FROM app_user WHERE user_id = 1;

\echo
\echo '>>> TESTE 13: apagar pelada que tem pagamento'
DELETE FROM game WHERE game_id = 1;

\echo
\echo '>>> TESTE 14 (deve funcionar): apagar time deixa os jogadores sem time (SET NULL)'
BEGIN;
DELETE FROM team WHERE game_id = 1 AND team_no = 2;
SELECT participant_no, guest_name, team_no FROM game_participant WHERE game_id = 1 ORDER BY 1;
ROLLBACK;

\echo
\echo '>>> TESTE 15 (deve funcionar): apagar pelada sem pagamento apaga as inscrições (CASCADE)'
BEGIN;
DELETE FROM game WHERE game_id = 3;
SELECT count(*) AS inscricoes_da_pelada_3 FROM game_participant WHERE game_id = 3;
ROLLBACK;

\echo
\echo '>>> TESTE 16 (deve funcionar): Felipe desiste e Henrique sai da espera'
BEGIN;
UPDATE game_participant SET status = 'cancelled', team_no = NULL WHERE game_id = 1 AND participant_no = 5;
UPDATE game_participant SET status = 'confirmed' WHERE game_id = 1 AND participant_no = 7;
SELECT participant_no, guest_name, status FROM game_participant WHERE game_id = 1 ORDER BY 1;
ROLLBACK;
