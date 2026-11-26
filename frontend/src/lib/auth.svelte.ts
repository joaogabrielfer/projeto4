import { api } from './api';
import { clearAuthToken, getAuthToken, setAuthToken } from './storage';
import type { AuthResponse, User } from './types';

class AuthStore {
  token = $state<string | null>(getAuthToken());
  user = $state<User | null>(null);
  loading = $state<boolean>(Boolean(getAuthToken()));

  get isAuthenticated(): boolean {
    return Boolean(this.token && this.user);
  }

  async restoreSession(): Promise<void> {
    const saved = getAuthToken();
    if (!saved) {
      this.token = null;
      this.user = null;
      this.loading = false;
      return;
    }

    this.loading = true;
    try {
      const user = await api.me(saved);
      this.token = saved;
      this.user = user;
    } catch {
      clearAuthToken();
      this.token = null;
      this.user = null;
    } finally {
      this.loading = false;
    }
  }

  setSession(res: AuthResponse): void {
    setAuthToken(res.token);
    this.token = res.token;
    this.user = res.user;
    this.loading = false;
  }

  logout(): void {
    clearAuthToken();
    this.token = null;
    this.user = null;
    this.loading = false;
  }
}

export const auth = new AuthStore();
