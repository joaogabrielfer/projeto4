<script lang="ts">
  import { onMount } from 'svelte';
  import { auth } from './lib/auth.svelte';
  import { router } from './lib/router.svelte';
  import AuthPage from './pages/AuthPage.svelte';
  import DashboardPage from './pages/DashboardPage.svelte';
  import GameFormPage from './pages/GameFormPage.svelte';
  import ManageGamePage from './pages/ManageGamePage.svelte';
  import PublicGamePage from './pages/PublicGamePage.svelte';

  onMount(() => {
    auth.restoreSession();
  });

  const route = $derived(router.current);

  $effect(() => {
    if (auth.loading) return;

    const current = route;
    const isProtected =
      current.name === 'dashboard' ||
      current.name === 'game-new' ||
      current.name === 'game-edit' ||
      current.name === 'game-manage';

    if (isProtected && !auth.isAuthenticated) {
      router.navigate('/login', true);
    } else if (
      (current.name === 'home' || current.name === 'login' || current.name === 'register') &&
      auth.isAuthenticated
    ) {
      router.navigate('/dashboard', true);
    }
  });

  function handleLogout() {
    auth.logout();
    router.navigate('/login', true);
  }
</script>

<header class="topbar">
  <div class="topbar-inner">
    <a
      href={auth.isAuthenticated ? '/dashboard' : '/'}
      class="brand"
      onclick={(e) => {
        e.preventDefault();
        router.navigate(auth.isAuthenticated ? '/dashboard' : '/');
      }}
    >
      Pelada
    </a>

    <nav class="topbar-nav">
      {#if auth.isAuthenticated && auth.user}
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => router.navigate('/dashboard')}
        >
          Minhas peladas
        </button>
        <button type="button" class="btn btn-secondary btn-sm" onclick={handleLogout}>
          Sair
        </button>
      {:else if route.name !== 'login' && route.name !== 'register'}
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => router.navigate('/login')}
        >
          Sou organizador
        </button>
      {/if}
    </nav>
  </div>
</header>

<main class="container">
  {#if route.name === 'public-game'}
    <PublicGamePage shareCode={route.shareCode} />
  {:else if auth.loading}
    <div class="card"><p class="muted" style="margin: 0;">Carregando...</p></div>
  {:else if route.name === 'home' || route.name === 'login'}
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
  {:else}
    <div class="card">
      <h1>Página não encontrada</h1>
      <p class="muted">O endereço acessado não existe.</p>
      <button
        type="button"
        class="btn btn-primary"
        onclick={() => router.navigate(auth.isAuthenticated ? '/dashboard' : '/')}
      >
        Ir para o início
      </button>
    </div>
  {/if}
</main>
