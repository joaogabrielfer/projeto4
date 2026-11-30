<script lang="ts">
  import { onMount } from 'svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import Confetti from './components/Confetti.svelte';
  import Icon from './components/Icon.svelte';
  import SiteFooter from './components/SiteFooter.svelte';
  import Toaster from './components/Toaster.svelte';
  import UserMenu from './components/UserMenu.svelte';
  import { auth } from './lib/auth.svelte';
  import { rise } from './lib/motion';
  import { router } from './lib/router.svelte';
  import AuthPage from './pages/AuthPage.svelte';
  import DashboardPage from './pages/DashboardPage.svelte';
  import FinancePage from './pages/FinancePage.svelte';
  import HelpPage from './pages/HelpPage.svelte';
  import LandingPage from './pages/LandingPage.svelte';
  import LegalPage from './pages/LegalPage.svelte';
  import ProfilePage from './pages/ProfilePage.svelte';
  import GameFormPage from './pages/GameFormPage.svelte';
  import ManageGamePage from './pages/ManageGamePage.svelte';
  import PublicGamePage from './pages/PublicGamePage.svelte';

  onMount(() => {
    auth.restoreSession();
  });

  let scrolled = $state(false);
  onMount(() => {
    const onScroll = () => (scrolled = window.scrollY > 8);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  });

  const route = $derived(router.current);
  const isAuthRoute = $derived(
    route.name === 'home' || route.name === 'login' || route.name === 'register',
  );
  const isLoginRoute = $derived(route.name === 'login' || route.name === 'register');
  const isWide = $derived(isAuthRoute);
  const pageKey = $derived(isLoginRoute ? 'auth' : router.pathname);

  $effect(() => {
    if (auth.loading) return;

    const current = route;
    const isProtected =
      current.name === 'dashboard' ||
      current.name === 'game-new' ||
      current.name === 'game-edit' ||
      current.name === 'game-manage' ||
      current.name === 'profile' ||
      current.name === 'finance';

    if (isProtected && !auth.isAuthenticated) {
      router.navigate('/login', true);
    } else if (isAuthRoute && auth.isAuthenticated) {
      router.navigate('/dashboard', true);
    }
  });

  function handleLogout() {
    auth.logout();
    router.navigate('/login', true);
  }

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<header class="topbar" class:scrolled>
  <div class="topbar-inner" class:wide={isWide}>
    <a
      href={auth.isAuthenticated ? '/dashboard' : '/'}
      class="brand"
      onclick={(e) => go(e, auth.isAuthenticated ? '/dashboard' : '/')}
    >
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 32 32" width="30" height="30">
          <defs>
            <linearGradient id="bm" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0" stop-color="#1B3170" />
              <stop offset="1" stop-color="#0A1530" />
            </linearGradient>
          </defs>
          <rect width="32" height="32" rx="9" fill="url(#bm)" />
          <circle cx="16" cy="16" r="6.5" fill="none" stroke="#7CE7B5" stroke-width="2" />
          <path d="M16 5v22" stroke="#7CE7B5" stroke-width="2" stroke-linecap="round" />
        </svg>
      </span>
      <span class="brand-word">pelada</span>
    </a>

    <nav class="nav" aria-label="Conta">
      {#if auth.isAuthenticated && auth.user}
        {#if route.name !== 'dashboard'}
          <a href="/dashboard" class="btn btn-ghost btn-sm hide-xs" onclick={(e) => go(e, '/dashboard')}>Minhas peladas</a>
        {/if}
        <UserMenu onlogout={handleLogout} />
      {:else if !auth.loading && !isLoginRoute}
        <a href="/login" class="btn btn-ghost btn-sm" onclick={(e) => go(e, '/login')}>Entrar</a>
        <a href="/register" class="btn btn-primary btn-sm" onclick={(e) => go(e, '/register')}>
          {route.name === 'public-game' ? 'Organizar uma pelada' : 'Começar grátis'}
        </a>
      {:else if route.name === 'login' || route.name === 'register'}
        <a href="/ajuda" class="btn btn-ghost btn-sm" onclick={(e) => go(e, '/ajuda')}>
          <Icon name="help" size={16} /> Ajuda
        </a>
      {/if}
    </nav>
  </div>
</header>

<main class="container" class:container-wide={isWide}>
  {#key pageKey}
    <div in:rise={{ y: 10, duration: 380 }}>
      {#if route.name === 'public-game'}
        <PublicGamePage shareCode={route.shareCode} />
      {:else if route.name === 'help'}
        <HelpPage />
      {:else if route.name === 'legal'}
        <LegalPage doc={route.doc} />
      {:else if auth.loading}
        <div class="stack" aria-busy="true" aria-label="Carregando">
          <div class="skeleton" style="height: 48px; width: 40%;"></div>
          <div class="skeleton" style="height: 240px;"></div>
        </div>
      {:else if route.name === 'home'}
        <LandingPage />
      {:else if route.name === 'login'}
        <AuthPage initialMode="login" />
      {:else if route.name === 'register'}
        <AuthPage initialMode="register" />
      {:else if route.name === 'dashboard'}
        <DashboardPage />
      {:else if route.name === 'game-new'}
        <GameFormPage />
      {:else if route.name === 'game-edit'}
        <GameFormPage gameId={route.id} />
      {:else if route.name === 'game-manage'}
        <ManageGamePage gameId={route.id} />
      {:else if route.name === 'profile'}
        <ProfilePage />
      {:else if route.name === 'finance'}
        <FinancePage />
      {:else}
        <div class="not-found">
          <p class="nf-code">404</p>
          <h1 class="page-title">Essa página saiu pela linha de fundo</h1>
          <p class="page-sub">Confira o endereço ou peça o link de novo para quem organizou a pelada.</p>
          <button
            type="button"
            class="btn btn-primary"
            style="margin-top: 1.5rem;"
            onclick={() => router.navigate(auth.isAuthenticated ? '/dashboard' : '/')}
          >
            Ir para o início
          </button>
        </div>
      {/if}
    </div>
  {/key}
</main>

{#if !isLoginRoute}
  <SiteFooter wide={isWide} />
{/if}

<ConfirmDialog />
<Toaster />
<Confetti />

<style>
  .topbar {
    position: sticky;
    top: 0;
    z-index: 40;
    background: transparent;
    border-bottom: 1px solid transparent;
    transition:
      border-color 0.25s ease,
      background-color 0.25s ease;
  }

  /* Transparent over the page atmosphere at the top; frosted once scrolled. */
  .topbar.scrolled {
    border-bottom-color: var(--line);
    background: rgba(247, 248, 250, 0.82);
    backdrop-filter: saturate(1.8) blur(14px);
    -webkit-backdrop-filter: saturate(1.8) blur(14px);
  }

  .topbar-inner {
    max-width: 820px;
    margin: 0 auto;
    padding: 0.6rem 1rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    min-height: 62px;
  }

  .topbar-inner.wide {
    max-width: 1140px;
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 0.55rem;
    text-decoration: none;
    border-radius: 10px;
  }

  .brand-mark {
    display: block;
    line-height: 0;
    transition: transform 0.4s var(--ease-spring);
  }

  .brand:hover .brand-mark {
    transform: rotate(-8deg) scale(1.06);
  }

  .brand-word {
    font-family: var(--font-display);
    font-weight: 750;
    font-size: 1.4rem;
    letter-spacing: -0.045em;
  }

  .nav {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }


  @media (max-width: 420px) {
    .hide-xs {
      display: none;
    }
  }

  .not-found {
    padding: 3rem 0;
  }

  .nf-code {
    font-family: var(--font-display);
    font-weight: 800;
    font-size: 6rem;
    line-height: 1;
    letter-spacing: -0.06em;
    background: linear-gradient(135deg, var(--night-2), var(--go));
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    margin-bottom: 0.5rem;
  }
</style>
