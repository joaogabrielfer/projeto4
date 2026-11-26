const AUTH_TOKEN_KEY = 'pelada_organizer_token';
const GUEST_TOKEN_PREFIX = 'pelada_guest_token:';

export function getAuthToken(): string | null {
  try {
    return localStorage.getItem(AUTH_TOKEN_KEY);
  } catch {
    return null;
  }
}

export function setAuthToken(token: string): void {
  try {
    localStorage.setItem(AUTH_TOKEN_KEY, token);
  } catch {
    // Ignore storage quota / private-mode restrictions
  }
}

export function clearAuthToken(): void {
  try {
    localStorage.removeItem(AUTH_TOKEN_KEY);
  } catch {
    // Ignore
  }
}

export function getGuestToken(shareCode: string): string | null {
  try {
    return localStorage.getItem(`${GUEST_TOKEN_PREFIX}${shareCode}`);
  } catch {
    return null;
  }
}

export function setGuestToken(shareCode: string, token: string): void {
  try {
    localStorage.setItem(`${GUEST_TOKEN_PREFIX}${shareCode}`, token);
  } catch {
    // Ignore
  }
}

export function clearGuestToken(shareCode: string): void {
  try {
    localStorage.removeItem(`${GUEST_TOKEN_PREFIX}${shareCode}`);
  } catch {
    // Ignore
  }
}
