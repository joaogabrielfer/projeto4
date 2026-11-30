/**
 * Organizer preferences. There is no backend endpoint for these yet, so they
 * live in this browser's localStorage. The game form reads the defaults.
 */
export interface Prefs {
  defaultSport: string;
  defaultFormat: string;
  defaultMaxPlayers: number;
  defaultPriceCents: number;
  defaultHour: number;
  notifyFull: boolean;
  notifyPayments: boolean;
  dailySummary: boolean;
}

const KEY = 'pelada_prefs';

const DEFAULTS: Prefs = {
  defaultSport: 'Futebol',
  defaultFormat: '7x7 Society',
  defaultMaxPlayers: 14,
  defaultPriceCents: 2500,
  defaultHour: 20,
  notifyFull: true,
  notifyPayments: true,
  dailySummary: false,
};

function load(): Prefs {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { ...DEFAULTS };
    return { ...DEFAULTS, ...JSON.parse(raw) };
  } catch {
    return { ...DEFAULTS };
  }
}

class PrefsStore {
  value = $state<Prefs>(load());

  save(next: Prefs): void {
    this.value = { ...next };
    try {
      localStorage.setItem(KEY, JSON.stringify(this.value));
    } catch {
      // Private mode / quota: keep the in-memory value for this session.
    }
  }

  reset(): void {
    this.save({ ...DEFAULTS });
  }
}

export const prefs = new PrefsStore();
