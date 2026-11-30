export type Route =
  | { name: 'home' }
  | { name: 'login' }
  | { name: 'register' }
  | { name: 'dashboard' }
  | { name: 'profile' }
  | { name: 'finance' }
  | { name: 'help' }
  | { name: 'legal'; doc: 'terms' | 'privacy' }
  | { name: 'game-new' }
  | { name: 'game-edit'; id: string }
  | { name: 'game-manage'; id: string }
  | { name: 'public-game'; shareCode: string }
  | { name: 'not-found' };

function parsePath(pathname: string): Route {
  const clean = pathname.replace(/\/+$/, '') || '/';

  if (clean === '/') return { name: 'home' };
  if (clean === '/login') return { name: 'login' };
  if (clean === '/register') return { name: 'register' };
  if (clean === '/dashboard') return { name: 'dashboard' };
  if (clean === '/games/new') return { name: 'game-new' };
  if (clean === '/perfil') return { name: 'profile' };
  if (clean === '/financeiro') return { name: 'finance' };
  if (clean === '/ajuda') return { name: 'help' };
  if (clean === '/termos') return { name: 'legal', doc: 'terms' };
  if (clean === '/privacidade') return { name: 'legal', doc: 'privacy' };

  const editMatch = clean.match(/^\/games\/([^/]+)\/edit$/);
  if (editMatch) {
    return { name: 'game-edit', id: decodeURIComponent(editMatch[1]) };
  }

  const manageMatch = clean.match(/^\/games\/([^/]+)$/);
  if (manageMatch) {
    return { name: 'game-manage', id: decodeURIComponent(manageMatch[1]) };
  }

  const publicMatch = clean.match(/^\/g\/([^/]+)$/);
  if (publicMatch) {
    return { name: 'public-game', shareCode: decodeURIComponent(publicMatch[1]) };
  }

  return { name: 'not-found' };
}

class RouterStore {
  pathname = $state(window.location.pathname);

  get current(): Route {
    return parsePath(this.pathname);
  }

  constructor() {
    window.addEventListener('popstate', () => {
      this.pathname = window.location.pathname;
    });
  }

  navigate(to: string, replace = false): void {
    if (to === this.pathname) return;
    if (replace) {
      window.history.replaceState({}, '', to);
    } else {
      window.history.pushState({}, '', to);
    }
    this.pathname = window.location.pathname;
    window.scrollTo({ top: 0, behavior: 'instant' });
  }
}

export const router = new RouterStore();
