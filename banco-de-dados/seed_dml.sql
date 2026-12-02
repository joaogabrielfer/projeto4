SET search_path TO pelada;

INSERT INTO app_user (full_name, email, is_verified) VALUES
    ('Rafael Monteiro', 'rafael@example.com', TRUE),
    ('Marina Duarte',   'marina@example.com', TRUE),
    ('Thiago Nunes',    'thiago@example.com', FALSE),
    ('Camila Rocha',    'camila@example.com', TRUE);

INSERT INTO password_credential (user_id, password_hash) VALUES
    (1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdDE$aGFzaDE'),
    (2, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdDI$aGFzaDI'),
    (3, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdDM$aGFzaDM');

INSERT INTO google_credential (user_id, google_sub) VALUES
    (2, '109876543210987654321'),
    (3, '100200300400500600700'),
    (4, '112233445566778899001');

INSERT INTO sport (name, players_per_team) VALUES
    ('Futebol society', 7),
    ('Futsal', 5),
    ('Futebol de campo', 11);

INSERT INTO position (code, name) VALUES
    ('GOL', 'Goleiro'),
    ('ZAG', 'Zagueiro'),
    ('ATA', 'Atacante');

INSERT INTO game (organizer_id, sport_id, name, location, starts_at, ends_at, max_players, price, share_code) VALUES
    (1, 1, 'Pelada de Quinta', 'Arena Boa Vista', now() + interval '2 days', now() + interval '2 days 1 hour', 6, 15.00, 'q7k2m9xa'),
    (2, 2, 'Futsal de Terça',  'Ginásio do SESC', now() + interval '6 days', now() + interval '6 days 1 hour', 10, 12.50, 'f5t3r8pz'),
    (3, 3, 'Racha de Domingo', 'Campo da Torre',  now() - interval '5 days', now() - interval '5 days' + interval '2 hours', 22, 0, 'r4d0m1ng');

INSERT INTO team (game_id, team_no, name) VALUES
    (1, 1, 'Time Verde'),
    (1, 2, 'Time Branco'),
    (3, 1, 'Com camisa');

INSERT INTO game_participant (game_id, participant_no, guest_name, guest_token_hash, status, team_no) VALUES
    (1, 1, 'Bruno Alves',    encode(sha256('t11'), 'hex'), 'confirmed', 1),
    (1, 2, 'Caio Mendes',    encode(sha256('t12'), 'hex'), 'confirmed', 2),
    (1, 3, 'Diego Rocha',    encode(sha256('t13'), 'hex'), 'confirmed', 1),
    (1, 4, 'Enzo Lima',      encode(sha256('t14'), 'hex'), 'confirmed', 2),
    (1, 5, 'Felipe Souza',   encode(sha256('t15'), 'hex'), 'confirmed', 1),
    (1, 6, 'João Pedro',     encode(sha256('t16'), 'hex'), 'confirmed', 2),
    (1, 7, 'Henrique Dias',  encode(sha256('t17'), 'hex'), 'waiting', NULL),
    (2, 1, 'Larissa Melo',   encode(sha256('t21'), 'hex'), 'confirmed', NULL),
    (2, 2, 'João Pedro',     encode(sha256('t22'), 'hex'), 'confirmed', NULL),
    (3, 1, 'Lucas Ferreira', encode(sha256('t31'), 'hex'), 'confirmed', 1),
    (3, 2, 'Mateus Araújo',  encode(sha256('t32'), 'hex'), 'confirmed', NULL);

UPDATE game SET status = 'finished' WHERE game_id = 3;

INSERT INTO payment (game_id, participant_no, amount, method) VALUES
    (1, 1, 15.00, 'simulated'),
    (1, 2, 15.00, 'pix'),
    (2, 1, 12.50, 'pix');

INSERT INTO participant_position (game_id, participant_no, position_id) VALUES
    (1, 1, 1),
    (1, 2, 3),
    (2, 1, 1);

SELECT g.game_id, g.name, g.status, g.max_players,
       count(*) FILTER (WHERE p.status = 'confirmed') AS confirmados,
       count(*) FILTER (WHERE p.status = 'waiting')   AS espera
  FROM game g JOIN game_participant p ON p.game_id = g.game_id
 GROUP BY g.game_id ORDER BY g.game_id;
