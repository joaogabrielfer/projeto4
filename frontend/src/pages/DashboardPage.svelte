<script lang="ts">
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { formatCurrency, formatDateTime, gameShareUrl, gameStatusLabel } from '../lib/format';
  import { router } from '../lib/router.svelte';
  import type { Game } from '../lib/types';

  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let copiedId = $state<string | null>(null);

  $effect(() => {
    const token = auth.token;
    if (!token) return;
    loadGames(token);
  });

  async function loadGames(token: string) {
    loading = true;
    error = null;
    try {
      games = await api.listMyGames(token);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível carregar suas peladas.';
    } finally {
      loading = false;
    }
  }

  async function copyLink(game: Game) {
    const url = gameShareUrl(game.share_code);
    try {
      await navigator.clipboard.writeText(url);
      copiedId = game.id;
      setTimeout(() => {
        if (copiedId === game.id) copiedId = null;
      }, 2000);
    } catch {
      window.prompt('Copie o link da pelada:', url);
    }
  }
</script>

<div class="row-between" style="margin-bottom: 1rem;">
  <div>
    <h1>Minhas peladas</h1>
    <p class="muted" style="margin: 0;">Crie jogos, compartilhe o link e acompanhe vagas e pagamentos.</p>
  </div>
  <button type="button" class="btn btn-primary" onclick={() => router.navigate('/games/new')}>
    + Nova pelada
  </button>
</div>

{#if error}
  <div class="alert alert-error">{error}</div>
{/if}

{#if loading}
  <div class="card"><p class="muted" style="margin: 0;">Carregando peladas...</p></div>
{:else if games.length === 0}
  <div class="card">
    <h2>Nenhuma pelada criada ainda</h2>
    <p class="muted">
      Crie sua primeira pelada para gerar um link compartilhável. Você não ocupa vaga automaticamente — se quiser jogar, basta entrar pelo link como convidado.
    </p>
    <button type="button" class="btn btn-primary" onclick={() => router.navigate('/games/new')}>
      Criar primeira pelada
    </button>
  </div>
{:else}
  {#each games as game (game.id)}
    <article class="card">
      <div class="row-between">
        <div>
          <h2 style="margin-bottom: 0.2rem;">{game.name}</h2>
          <p class="muted small" style="margin: 0;">
            {game.sport} · {game.format} · {formatDateTime(game.starts_at)}
          </p>
        </div>
        <span class={`badge badge-${game.status}`}>{gameStatusLabel(game.status)}</span>
      </div>

      <p class="muted small" style="margin-top: 0.5rem; margin-bottom: 0;">
        Local: <strong>{game.location_name}</strong>
        {#if game.location_address}
          — {game.location_address}
        {/if}
        · {formatCurrency(game.price_cents)}
      </p>

      <div class="stats">
        <div class="stat">
          <div class="stat-value">{game.confirmed_count}/{game.max_players}</div>
          <div class="stat-label">Confirmados</div>
        </div>
        <div class="stat">
          <div class="stat-value">{game.waiting_count}</div>
          <div class="stat-label">Lista de espera</div>
        </div>
        <div class="stat">
          <div class="stat-value">{game.paid_count}/{game.confirmed_count}</div>
          <div class="stat-label">Pagos (simulado)</div>
        </div>
      </div>

      <div class="row">
        <button
          type="button"
          class="btn btn-primary btn-sm"
          onclick={() => router.navigate(`/games/${game.id}`)}
        >
          Gerenciar
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => copyLink(game)}
        >
          {copiedId === game.id ? 'Link copiado!' : 'Copiar link'}
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => router.navigate(`/g/${game.share_code}`)}
        >
          Abrir página pública
        </button>
        {#if game.status === 'open'}
          <button
            type="button"
            class="btn btn-secondary btn-sm"
            onclick={() => router.navigate(`/games/${game.id}/edit`)}
          >
            Editar
          </button>
        {/if}
      </div>
    </article>
  {/each}
{/if}
