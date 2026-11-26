<script lang="ts">
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { router } from '../lib/router.svelte';

  let { initialMode = 'login' }: { initialMode?: 'login' | 'register' } = $props();

  let mode = $state<'login' | 'register'>('login');
  let name = $state('');
  let email = $state('');
  let password = $state('');
  let submitting = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    mode = initialMode;
    error = null;
  });

  function switchMode(next: 'login' | 'register') {
    mode = next;
    error = null;
    router.navigate(next === 'login' ? '/login' : '/register', true);
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    submitting = true;

    try {
      const res =
        mode === 'register'
          ? await api.register(name, email, password)
          : await api.login(email, password);
      auth.setSession(res);
      router.navigate('/dashboard', true);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao autenticar.';
    } finally {
      submitting = false;
    }
  }
</script>

<div class="card" style="max-width: 440px; margin: 1.5rem auto 0;">
  <h1>{mode === 'login' ? 'Área do Organizador' : 'Criar conta de Organizador'}</h1>
  <p class="muted">
    Apenas organizadores precisam de conta. Jogadores convidados entram pelo link da pelada usando só o nome.
  </p>

  <div class="tabs">
    <button
      type="button"
      class="tab"
      class:tab-active={mode === 'login'}
      onclick={() => switchMode('login')}
    >
      Entrar
    </button>
    <button
      type="button"
      class="tab"
      class:tab-active={mode === 'register'}
      onclick={() => switchMode('register')}
    >
      Criar conta
    </button>
  </div>

  {#if error}
    <div class="alert alert-error">{error}</div>
  {/if}

  <form class="stack" onsubmit={handleSubmit}>
    {#if mode === 'register'}
      <div class="field">
        <label for="name">Nome</label>
        <input
          id="name"
          type="text"
          bind:value={name}
          placeholder="Seu nome"
          required
          maxlength="100"
          autocomplete="name"
        />
      </div>
    {/if}

    <div class="field">
      <label for="email">E-mail</label>
      <input
        id="email"
        type="email"
        bind:value={email}
        placeholder="voce@exemplo.com"
        required
        autocomplete="email"
      />
    </div>

    <div class="field">
      <label for="password">Senha</label>
      <input
        id="password"
        type="password"
        bind:value={password}
        placeholder={mode === 'register' ? 'Mínimo 8 caracteres' : 'Sua senha'}
        required
        minlength={mode === 'register' ? 8 : 1}
        autocomplete={mode === 'register' ? 'new-password' : 'current-password'}
      />
    </div>

    <button type="submit" class="btn btn-primary btn-full" disabled={submitting}>
      {#if submitting}
        Aguarde...
      {:else if mode === 'register'}
        Criar conta
      {:else}
        Entrar
      {/if}
    </button>
  </form>
</div>
