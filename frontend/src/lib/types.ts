export interface User {
  id: string;
  name: string;
  email: string;
  created_at: string;
}

export interface AuthResponse {
  token: string;
  user: User;
}

export type GameStatus = 'open' | 'cancelled' | 'finished';
export type ParticipantStatus = 'confirmed' | 'waiting' | 'cancelled';
export type PaymentStatus = 'pending' | 'paid';

export interface Game {
  id: string;
  organizer_id: string;
  name: string;
  description: string | null;
  sport: string;
  format: string;
  starts_at: string;
  location_name: string;
  location_address: string | null;
  max_players: number;
  price_cents: number;
  status: GameStatus;
  share_code: string;
  created_at: string;
  confirmed_count: number;
  waiting_count: number;
  paid_count: number;
  spots_available: number;
}

export interface PublicParticipant {
  id: string;
  guest_name: string;
  status: ParticipantStatus;
  payment_status: PaymentStatus;
  joined_at: string;
}

export interface PublicGameResponse {
  game: Game;
  confirmed: PublicParticipant[];
  waiting: PublicParticipant[];
}

export interface Participant {
  id: string;
  game_id: string;
  guest_name: string;
  status: ParticipantStatus;
  payment_status: PaymentStatus;
  joined_at: string;
  updated_at: string;
  waitlist_position: number | null;
}

export interface JoinGameResponse {
  participant: Participant;
  guest_token?: string;
  recovered: boolean;
}

export interface CancelParticipationResponse {
  participant: Participant;
  promoted_participant_id: string | null;
}

export interface OrganizerParticipantsResponse {
  game: Game;
  confirmed: Participant[];
  waiting: Participant[];
  cancelled: Participant[];
}

export interface CreateGamePayload {
  name: string;
  description: string | null;
  sport: string;
  format: string;
  starts_at: string;
  location_name: string;
  location_address: string | null;
  max_players: number;
  price_cents: number;
}

export interface UpdateGamePayload {
  name?: string;
  description?: string | null;
  sport?: string;
  format?: string;
  starts_at?: string;
  location_name?: string;
  location_address?: string | null;
  max_players?: number;
  price_cents?: number;
  status?: GameStatus;
}
