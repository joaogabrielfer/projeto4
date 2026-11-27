CREATE TABLE IF NOT EXISTS games (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organizer_id UUID NOT NULL REFERENCES users(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    description TEXT,
    sport TEXT NOT NULL CHECK (length(trim(sport)) > 0),
    format TEXT NOT NULL CHECK (length(trim(format)) > 0),
    starts_at TIMESTAMPTZ NOT NULL,
    location_name TEXT NOT NULL CHECK (length(trim(location_name)) > 0),
    location_address TEXT,
    max_players INT NOT NULL CHECK (max_players > 0),
    price_cents INT NOT NULL CHECK (price_cents >= 0),
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'cancelled', 'finished')),
    share_code TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_games_organizer_id ON games (organizer_id, starts_at DESC);
