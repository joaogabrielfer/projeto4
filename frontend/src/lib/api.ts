import type {
  AuthResponse,
  CancelParticipationResponse,
  CreateGamePayload,
  Game,
  JoinGameResponse,
  OrganizerParticipantsResponse,
  Participant,
  PublicGameResponse,
  UpdateGamePayload,
  User,
} from './types';

const API_BASE = (import.meta.env.VITE_API_URL ?? '').replace(/\/$/, '');

export class ApiError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

interface RequestOptions {
  method?: 'GET' | 'POST' | 'PATCH' | 'DELETE';
  body?: unknown;
  token?: string | null;
  guestToken?: string | null;
}

async function request<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = {};

  if (options.body !== undefined) {
    headers['Content-Type'] = 'application/json';
  }
  if (options.token) {
    headers['Authorization'] = `Bearer ${options.token}`;
  }
  if (options.guestToken) {
    headers['X-Guest-Token'] = options.guestToken;
  }

  let res: Response;
  try {
    res = await fetch(`${API_BASE}${path}`, {
      method: options.method ?? 'GET',
      headers,
      body: options.body !== undefined ? JSON.stringify(options.body) : undefined,
    });
  } catch {
    throw new ApiError(0, 'NETWORK_ERROR', 'Não foi possível conectar ao servidor.');
  }

  const text = await res.text();
  const parsed = text ? safeJsonParse(text) : null;

  if (!res.ok) {
    const code = parsed?.error?.code ?? 'REQUEST_FAILED';
    const message = parsed?.error?.message ?? 'Erro inesperado na requisição.';
    throw new ApiError(res.status, code, message);
  }

  return parsed as T;
}

function safeJsonParse(text: string): any {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

export const api = {
  // Organizer auth
  register(name: string, email: string, password: string): Promise<AuthResponse> {
    return request<AuthResponse>('/api/auth/register', {
      method: 'POST',
      body: { name, email, password },
    });
  },

  login(email: string, password: string): Promise<AuthResponse> {
    return request<AuthResponse>('/api/auth/login', {
      method: 'POST',
      body: { email, password },
    });
  },

  me(token: string): Promise<User> {
    return request<User>('/api/auth/me', { token });
  },

  // Organizer games
  createGame(token: string, payload: CreateGamePayload): Promise<Game> {
    return request<Game>('/api/games', {
      method: 'POST',
      token,
      body: payload,
    });
  },

  listMyGames(token: string): Promise<Game[]> {
    return request<Game[]>('/api/me/games', { token });
  },

  updateGame(token: string, gameId: string, payload: UpdateGamePayload): Promise<Game> {
    return request<Game>(`/api/games/${encodeURIComponent(gameId)}`, {
      method: 'PATCH',
      token,
      body: payload,
    });
  },

  listGameParticipants(token: string, gameId: string): Promise<OrganizerParticipantsResponse> {
    return request<OrganizerParticipantsResponse>(
      `/api/games/${encodeURIComponent(gameId)}/participants`,
      { token },
    );
  },

  // Public game & guest actions
  getPublicGame(shareCode: string): Promise<PublicGameResponse> {
    return request<PublicGameResponse>(`/api/g/${encodeURIComponent(shareCode)}`);
  },

  joinGame(
    shareCode: string,
    guestName: string,
    existingGuestToken?: string | null,
  ): Promise<JoinGameResponse> {
    return request<JoinGameResponse>(
      `/api/g/${encodeURIComponent(shareCode)}/participants`,
      {
        method: 'POST',
        guestToken: existingGuestToken,
        body: { guest_name: guestName },
      },
    );
  },

  getMyParticipation(shareCode: string, guestToken: string): Promise<Participant> {
    return request<Participant>(
      `/api/g/${encodeURIComponent(shareCode)}/participants/me`,
      { guestToken },
    );
  },

  cancelMyParticipation(
    shareCode: string,
    guestToken: string,
  ): Promise<CancelParticipationResponse> {
    return request<CancelParticipationResponse>(
      `/api/g/${encodeURIComponent(shareCode)}/participants/me/cancel`,
      { method: 'POST', guestToken },
    );
  },

  mockPayment(shareCode: string, guestToken: string): Promise<Participant> {
    return request<Participant>(
      `/api/g/${encodeURIComponent(shareCode)}/participants/me/mock-payment`,
      { method: 'POST', guestToken },
    );
  },
};
