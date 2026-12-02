-- =====================================================================
--  Pelada — Carga de dados (DML)
--  SGBD: PostgreSQL 16 — executar DEPOIS de ddl.sql
--  Execução:  psql -d <banco> -f seed_dml.sql
--
--  As datas são relativas a now(), então a massa de dados fica coerente
--  (pelada futura é futura, encerrada é passada) no dia em que rodar.
--  Os IDs gerados por IDENTITY saem 1, 2, 3... pois o esquema é recriado.
-- =====================================================================

BEGIN;
SET search_path TO pelada;

-- ---------------------------------------------------------------------
-- Domínios (tabelas de referência)
-- ---------------------------------------------------------------------
INSERT INTO sport (name, players_per_team) VALUES
    ('Futebol society',   7),   -- sport_id 1
    ('Futsal',            5),   -- 2
    ('Futebol de campo', 11),   -- 3
    ('Vôlei',             6);   -- 4

INSERT INTO position (code, name) VALUES
    ('GOL', 'Goleiro'),         -- position_id 1
    ('ZAG', 'Zagueiro'),        -- 2
    ('LAT', 'Lateral'),         -- 3
    ('MEI', 'Meio-campo'),      -- 4
    ('ATA', 'Atacante');        -- 5

-- ---------------------------------------------------------------------
-- Organizadores e credenciais (especialização sobreposta)
-- ---------------------------------------------------------------------
INSERT INTO app_user (full_name, email, email_verified_at, created_at) VALUES
    ('Rafael Monteiro', 'rafael.monteiro@example.com', now() - interval '59 days', now() - interval '60 days'), -- 1
    ('Marina Duarte',   'marina.duarte@example.com',   now() - interval '44 days', now() - interval '45 days'), -- 2
    ('Thiago Nunes',    'thiago.nunes@example.com',    NULL,                       now() - interval '20 days'), -- 3
    ('Camila Rocha',    'camila.rocha@example.com',    now() - interval '9 days',  now() - interval '10 days'); -- 4

-- Hashes Argon2 ilustrativos (formato PHC real, senhas fictícias).
INSERT INTO password_credential (user_id, password_hash) VALUES
    (1, '$argon2id$v=19$m=19456,t=2,p=1$c2VlZHNhbHQx$Zm9vYmFyYmF6cXV4cXV1eHF1dXhxdXV4cXV1eA'),
    (2, '$argon2id$v=19$m=19456,t=2,p=1$c2VlZHNhbHQy$YmFyYmF6cXV4Zm9vcXV1eHF1dXhxdXV4cXV1eA'),
    (3, '$argon2id$v=19$m=19456,t=2,p=1$c2VlZHNhbHQz$YmF6cXV4Zm9vYmFycXV1eHF1dXhxdXV4cXV1eA');

-- Marina tem senha E Google (sobreposição); Camila entra só com Google.
INSERT INTO google_credential (user_id, google_sub) VALUES
    (2, '109876543210987654321'),
    (4, '112233445566778899001'),
    (1, '100200300400500600700');

-- ---------------------------------------------------------------------
-- Peladas. Todas nascem 'open' (o trigger só aceita inscrição em pelada
-- aberta); depois a 3 é encerrada e a 4 cancelada, como na vida real.
-- ---------------------------------------------------------------------
INSERT INTO game (organizer_id, sport_id, name, description, format, starts_at, ends_at,
                  location_name, location_address, max_players, price, share_code, created_at)
VALUES
    (1, 1, 'Pelada de Quinta', 'Traz colete! Quem pagar primeiro escolhe o time.', '6x6',
     now() + interval '2 days', now() + interval '2 days 1 hour',
     'Arena Boa Vista', 'Rua das Palmeiras, 120 - Recife', 6, 15.00, 'q7k2m9xa', now() - interval '3 days'),   -- 1 (vai lotar)
    (2, 2, 'Futsal de Terça', NULL, '5x5',
     now() + interval '6 days', now() + interval '6 days 90 minutes',
     'Ginásio do SESC', 'Av. Norte, 900 - Recife', 10, 12.50, 'f5t3r8pz', now() - interval '1 day'),            -- 2
    (3, 3, 'Racha de Domingo', 'Campo do bairro, sem custo.', '11x11',
     now() - interval '5 days', now() - interval '5 days' + interval '2 hours',
     'Campo da Torre', NULL, 22, 0.00, 'r4d0m1ng', now() - interval '12 days'),                                  -- 3 (grátis, encerrada)
    (4, 4, 'Vôlei na Praia', 'Cancelado por chuva.', '6x6',
     now() + interval '1 day', NULL,
     'Praia de Boa Viagem', 'Posto 5', 12, 10.00, 'v0l31pr4', now() - interval '4 days');                        -- 4 (cancelada)

-- ---------------------------------------------------------------------
-- Times (entidade fraca de game)
-- ---------------------------------------------------------------------
INSERT INTO team (game_id, team_no, name, color) VALUES
    (1, 1, 'Time Verde',  'verde'),
    (1, 2, 'Time Branco', 'branco'),
    (3, 1, 'Com camisa',  'azul'),
    (3, 2, 'Sem camisa',  NULL);

-- ---------------------------------------------------------------------
-- Inscrições (entidade fraca de game). guest_token_hash = SHA-256 do
-- token do aparelho; aqui geramos a partir de um texto fictício.
-- ---------------------------------------------------------------------

-- Pelada 1: 6 vagas -> 6 confirmados, depois 2 na espera.
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status, team_no, joined_at) VALUES
    (1, 1, 'Bruno Alves',    encode(sha256('tok-1-1'::bytea), 'hex'), 'confirmed', 1, now() - interval '70 hours'),
    (1, 2, 'Caio Mendes',    encode(sha256('tok-1-2'::bytea), 'hex'), 'confirmed', 2, now() - interval '69 hours'),
    (1, 3, 'Diego Rocha',    encode(sha256('tok-1-3'::bytea), 'hex'), 'confirmed', 1, now() - interval '60 hours'),
    (1, 4, 'Enzo Lima',      encode(sha256('tok-1-4'::bytea), 'hex'), 'confirmed', 2, now() - interval '50 hours'),
    (1, 5, 'Felipe Souza',   encode(sha256('tok-1-5'::bytea), 'hex'), 'confirmed', 1, now() - interval '40 hours'),
    (1, 6, 'João Pedro',     encode(sha256('tok-1-6'::bytea), 'hex'), 'confirmed', 2, now() - interval '30 hours'),
    (1, 7, 'Gabriel Costa',  encode(sha256('tok-1-7'::bytea), 'hex'), 'waiting',   NULL, now() - interval '20 hours'),
    (1, 8, 'Henrique Dias',  encode(sha256('tok-1-8'::bytea), 'hex'), 'waiting',   NULL, now() - interval '10 hours');

-- Pelada 2
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status, joined_at) VALUES
    (2, 1, 'Larissa Melo',   encode(sha256('tok-2-1'::bytea), 'hex'), 'confirmed', now() - interval '20 hours'),
    (2, 2, 'Pedro Henrique', encode(sha256('tok-2-2'::bytea), 'hex'), 'confirmed', now() - interval '18 hours'),
    (2, 3, 'Igor Martins',   encode(sha256('tok-2-3'::bytea), 'hex'), 'confirmed', now() - interval '12 hours'),
    (2, 4, 'João Pedro',     encode(sha256('tok-2-4'::bytea), 'hex'), 'confirmed', now() - interval '2 hours'); -- mesmo nome, outra pessoa/token

-- Pelada 3 (grátis)
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status, team_no, joined_at) VALUES
    (3, 1, 'Lucas Ferreira', encode(sha256('tok-3-1'::bytea), 'hex'), 'confirmed', 1, now() - interval '10 days'),
    (3, 2, 'Mateus Araújo',  encode(sha256('tok-3-2'::bytea), 'hex'), 'confirmed', 2, now() - interval '9 days'),
    (3, 3, 'Vinícius Lopes', encode(sha256('tok-3-3'::bytea), 'hex'), 'confirmed', 1, now() - interval '8 days'),
    (3, 4, 'Rodrigo Pires',  encode(sha256('tok-3-4'::bytea), 'hex'), 'confirmed', 2, now() - interval '8 days');

-- Pelada 4
INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status, joined_at) VALUES
    (4, 1, 'Beatriz Lima',   encode(sha256('tok-4-1'::bytea), 'hex'), 'confirmed', now() - interval '3 days'),
    (4, 2, 'Sofia Ramos',    encode(sha256('tok-4-2'::bytea), 'hex'), 'confirmed', now() - interval '2 days'),
    (4, 3, 'Ana Clara',      encode(sha256('tok-4-3'::bytea), 'hex'), 'confirmed', now() - interval '1 day');

-- Ciclo de vida: desistência na pelada 1 -> o 1º da espera sobe.
UPDATE game_participant SET status = 'cancelled', team_no = NULL, cancelled_at = now() - interval '5 hours', updated_at = now()
 WHERE game_id = 1 AND participant_no = 3;              -- Diego desiste
UPDATE game_participant SET status = 'confirmed', updated_at = now()
 WHERE game_id = 1 AND participant_no = 7;              -- Gabriel (1º da espera) é promovido

-- Peladas que mudam de estado depois das inscrições.
UPDATE game SET status = 'finished', updated_at = now() WHERE game_id = 3;
UPDATE game SET status = 'cancelled', updated_at = now() WHERE game_id = 4;

-- ---------------------------------------------------------------------
-- Pagamentos (1:1 com a inscrição) — valor = preço da pelada.
-- ---------------------------------------------------------------------
INSERT INTO payment (game_id, participant_no, amount, method, status, created_at, confirmed_at) VALUES
    (1, 1, 15.00, 'simulated', 'confirmed', now() - interval '60 hours', now() - interval '60 hours'),
    (1, 2, 15.00, 'simulated', 'confirmed', now() - interval '40 hours', now() - interval '40 hours'),
    (1, 4, 15.00, 'pix',       'confirmed', now() - interval '30 hours', now() - interval '29 hours'),
    (2, 1, 12.50, 'pix',       'pending',   now() - interval '3 hours',  NULL),
    (2, 2, 12.50, 'pix',       'confirmed', now() - interval '15 hours', now() - interval '14 hours'),
    (4, 1, 10.00, 'simulated', 'refunded',  now() - interval '2 days',   now() - interval '1 day');

-- ---------------------------------------------------------------------
-- Posições preferidas (N:M)
-- ---------------------------------------------------------------------
INSERT INTO participant_position (game_id, participant_no, position_id, preference) VALUES
    (1, 1, 1, 1),   -- Bruno: goleiro
    (1, 2, 4, 1),   -- Caio: meio...
    (1, 2, 5, 2),   -- ...ou atacante
    (1, 4, 2, 1),   -- Enzo: zagueiro
    (1, 4, 3, 2),   -- ...ou lateral
    (2, 1, 1, 1),   -- Larissa: goleira
    (3, 1, 5, 1);   -- Lucas: atacante

COMMIT;

-- Conferência rápida
SET search_path TO pelada;
SELECT * FROM v_game_summary ORDER BY game_id;
