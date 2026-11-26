<script lang="ts">
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { formatCurrency, formatDateTime, gameShareUrl, gameStatusLabel } from '../lib/format';
  import { router } from '../lib/router.svelte';
  import type { GameStatus, OrganizerParticipantsResponse } from '../lib/types';

  let { gameId }: { gameId: string } = $props();

  let data = $state<OrganizerParticipantsResponse | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let actionBusy = $state(false);
  let copied = $state(false);

  $effect(() => {
    const token = auth.token;
    const id = gameId;
    if (token && id) {
      loadData(token, id);
    }
  });

  async function loadData(token: string, id: string) {
    loading = true;
    error = null;
    try {
      data = await api.listGameParticipants(token, id);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao carregar pelada.';
    } finally {
      loading = false;
    }
  }

  async function copyShareLink() {
    if (!data) return;
    const url = gameShareUrl(data.game.share_code);
    try {
      await navigator.clipboard.writeText(url);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      window.prompt('Copie o link da pelada:', url);
    }
  }

  async function changeStatus(status: GameStatus) {
    const token = auth.token;
    if (!token || !data) return;

    const label = status === 'cancelled' ? 'cancelar' : 'encerrar';
    if (!window.confirm(`Tem certeza que deseja ${label} esta pelada?`)) {
      return;
    }

    actionBusy = true;
    error = null;
    try {
      await api.updateGame(token, data.game.id, { status });
      await loadData(token, data.game.id);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao atualizar status.';
    } finally {
      actionBusy = false;
    }
  }
</script>

<div class="row-between" style="margin-bottom: 1rem;">
  <button type="button" class="btn btn-secondary btn-sm" onclick={() => router.navigate('/dashboard')}>
    ← Minhas peladas
  </button>
  {#if data && auth.token}
    <button
      type="button"
      class="btn btn-secondary btn-sm"
      onclick={() => auth.token && loadData(auth.token, gameId)}
    >
      Atualizar
    </button>
  {/if}
</div>

{#if error}
  <div class="alert alert-error">{error}</div>
{/if}

{#if loading}
  <div class="card"><p class="muted" style="margin: 0;">Carregando painel...</p></div>
{:else if data}
  {@const game = data.game}

  <section class="card">
    <div class="row-between">
      <div>
        <h1>{game.name}</h1>
        <p class="muted small" style="margin: 0;">{game.sport} · {game.format}</p>
      </div>
      <span class={`badge badge-${game.status}`}>{gameStatusLabel(game.status)}</span>
    </div>

    {#if game.description}
      <p style="margin-top: 0.75rem;">{game.description}</p>
    {/if}

    <div class="meta-grid">
      <div><strong>Quando:</strong> {formatDateTime(game.starts_at)}</div>
      <div><strong>Valor:</strong> {formatCurrency(game.price_cents)}</div>
      <div>
        <strong>Local:</strong> {game.location_name}
        {#if game.location_address}
          <span class="muted">({game.location_address})</span>
        {/if}
      </div>
      <div><strong>Código:</strong> <code>{game.share_code}</code></div>
    </div>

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
      <button type="button" class="btn btn-primary btn-sm" onclick={copyShareLink}>
        {copied ? 'Link copiado!' : 'Copiar link de convite'}
      </button>
      <button
        type="button"
        class="btn btn-secondary btn-sm"
        onclick={() => router.navigate(`/g/${game.share_code}`)}
      >
        Página pública (entrar como jogador)
      </button>
      {#if game.status === 'open'}
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => router.navigate(`/games/${game.id}/edit`)}
        >
          Editar
        </button>
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          disabled={actionBusy}
          onclick={() => changeStatus('finished')}
        >
          Encerrar
        </button>
        <button
          type="button"
          class="btn btn-danger-outline btn-sm"
          disabled={actionBusy}
          onclick={() => changeStatus('cancelled')}
        >
          Cancelar pelada
        </button>
      {/if}
    </div>
  </section>

  <section class="card">
    <h2>Confirmados ({data.confirmed.length}/{game.max_players})</h2>
    {#if data.confirmed.length === 0}
      <p class="muted" style="margin: 0;">Nenhum jogador confirmado ainda.</p>
    {:else}
      <ul class="list">
        {#each data.confirmed as p, idx (p.id)}
          <li class="list-item">
            <div>
              <strong>{idx + 1}. {p.guest_name}</strong>
              <div class="muted small">Entrou em {formatDateTime(p.joined_at)}</div>
            </div>
            <span class={`badge badge-${p.payment_status}`}>
              {p.payment_status === 'paid' ? 'Pago (simulado)' : 'Pendente'}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="card">
    <h2>Lista de espera ({data.waiting.length})</h2>
    {#if data.waiting.length === 0}
      <p class="muted" style="margin: 0;">Ninguém na fila de espera.</p>
    {:else}
      <ul class="list">
        {#each data.waiting as p (p.id)}
          <li class="list-item">
            <div>
              <strong>#{p.waitlist_position} {p.guest_name}</strong>
              <div class="muted small">Entrou em {formatDateTime(p.joined_at)}</div>
            </div>
            <span class="badge badge-waiting">Em espera</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  {#if data.cancelled.length > 0}
    <section class="card">
      <h2>Desistências ({data.cancelled.length})</h2>
      <ul class="list">
        {#each data.cancelled as p (p.id)}
          <li class="list-item">
            <div>
              <strong>{p.guest_name}</strong>
              <div class="muted small">Cancelou em {formatDateTime(p.updated_at)}</div>
            </div>
            <span class="badge badge-cancelled">Cancelado</span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{/if}
