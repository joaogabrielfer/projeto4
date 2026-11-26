<script lang="ts">
  import { api, ApiError } from '../lib/api';
  import { formatCurrency, formatDateTime, gameStatusLabel } from '../lib/format';
  import { clearGuestToken, getGuestToken, setGuestToken } from '../lib/storage';
  import type { Participant, PublicGameResponse } from '../lib/types';

  let { shareCode }: { shareCode: string } = $props();

  let publicGame = $state<PublicGameResponse | null>(null);
  let myParticipation = $state<Participant | null>(null);
  let guestToken = $state<string | null>(null);

  let guestName = $state('');
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);

  const isActiveParticipant = $derived(
    myParticipation !== null &&
      (myParticipation.status === 'confirmed' || myParticipation.status === 'waiting'),
  );

  $effect(() => {
    const code = shareCode;
    loadAll(code);
  });

  async function loadAll(code: string) {
    loading = true;
    error = null;
    try {
      const gameData = await api.getPublicGame(code);
      publicGame = gameData;

      const savedToken = getGuestToken(code);
      guestToken = savedToken;

      if (savedToken) {
        try {
          myParticipation = await api.getMyParticipation(code, savedToken);
        } catch (err) {
          if (err instanceof ApiError && err.status === 401) {
            clearGuestToken(code);
            guestToken = null;
            myParticipation = null;
          }
        }
      } else {
        myParticipation = null;
      }
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Pelada não encontrada.';
      publicGame = null;
    } finally {
      loading = false;
    }
  }

  async function handleJoin(e: SubmitEvent) {
    e.preventDefault();
    if (!publicGame) return;

    error = null;
    notice = null;
    busy = true;

    try {
      const res = await api.joinGame(shareCode, guestName, guestToken);
      if (res.guest_token) {
        setGuestToken(shareCode, res.guest_token);
        guestToken = res.guest_token;
      }
      myParticipation = res.participant;
      guestName = '';

      if (res.recovered) {
        notice = 'Sua inscrição anterior neste navegador foi recuperada.';
      } else if (res.participant.status === 'confirmed') {
        notice = 'Presença confirmada! Sua vaga está garantida.';
      } else {
        notice = `Vagas preenchidas — você entrou na lista de espera na posição #${res.participant.waitlist_position}.`;
      }

      publicGame = await api.getPublicGame(shareCode);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível entrar na pelada.';
    } finally {
      busy = false;
    }
  }

  async function handleMockPayment() {
    if (!guestToken) return;
    error = null;
    notice = null;
    busy = true;

    try {
      myParticipation = await api.mockPayment(shareCode, guestToken);
      notice = 'Pagamento simulado confirmado! (Nenhum valor real foi cobrado.)';
      publicGame = await api.getPublicGame(shareCode);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao simular pagamento.';
    } finally {
      busy = false;
    }
  }

  async function handleCancel() {
    if (!guestToken) return;
    if (!window.confirm('Tem certeza que deseja cancelar sua participação?')) {
      return;
    }

    error = null;
    notice = null;
    busy = true;

    try {
      const res = await api.cancelMyParticipation(shareCode, guestToken);
      myParticipation = res.participant;
      notice = res.promoted_participant_id
        ? 'Sua participação foi cancelada e o próximo jogador da fila foi promovido automaticamente.'
        : 'Sua participação foi cancelada.';
      publicGame = await api.getPublicGame(shareCode);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao cancelar participação.';
    } finally {
      busy = false;
    }
  }
</script>

{#if error}
  <div class="alert alert-error">{error}</div>
{/if}

{#if notice}
  <div class="alert alert-success">{notice}</div>
{/if}

{#if loading}
  <div class="card"><p class="muted" style="margin: 0;">Carregando pelada...</p></div>
{:else if publicGame}
  {@const game = publicGame.game}

  <section class="card">
    <div class="row-between">
      <div>
        <h1>{game.name}</h1>
        <p class="muted small" style="margin: 0;">{game.sport} · {game.format}</p>
      </div>
      <div class="row">
        <span class={`badge badge-${game.status}`}>{gameStatusLabel(game.status)}</span>
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => loadAll(shareCode)}
        >
          Atualizar
        </button>
      </div>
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
          <div class="muted small">{game.location_address}</div>
        {/if}
      </div>
      <div>
        <strong>Vagas livres:</strong>
        {game.spots_available > 0 ? `${game.spots_available} disponíveis` : 'Lotada (fila de espera)'}
      </div>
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
        <div class="stat-value">{game.paid_count}</div>
        <div class="stat-label">Pagos</div>
      </div>
    </div>
  </section>

  <!-- Caller participation card -->
  <section class="card card-highlight">
    {#if isActiveParticipant && myParticipation}
      <div class="row-between" style="margin-bottom: 0.65rem;">
        <h2 style="margin: 0;">Sua inscrição</h2>
        {#if myParticipation.status === 'confirmed'}
          <span class="badge badge-confirmed">Confirmado</span>
        {:else}
          <span class="badge badge-waiting">
            Lista de espera #{myParticipation.waitlist_position}
          </span>
        {/if}
      </div>

      <p style="margin-bottom: 0.5rem;">
        Participando como <strong>{myParticipation.guest_name}</strong>.
      </p>

      {#if myParticipation.status === 'confirmed'}
        <div class="row" style="margin-bottom: 0.75rem;">
          <span class="muted small">Pagamento:</span>
          <span class={`badge badge-${myParticipation.payment_status}`}>
            {myParticipation.payment_status === 'paid' ? 'Pago (simulado)' : 'Pendente'}
          </span>
        </div>

        {#if myParticipation.payment_status === 'pending' && game.status === 'open'}
          <div class="stack" style="margin-bottom: 0.85rem;">
            <button
              type="button"
              class="btn btn-success btn-full"
              disabled={busy}
              onclick={handleMockPayment}
            >
              {busy ? 'Processando...' : 'Simular pagamento'}
            </button>
            <div class="sim-notice">
              Simulação — nenhum valor será cobrado.
            </div>
          </div>
        {/if}
      {:else}
        <p class="muted small">
          Assim que alguém desistir ou novas vagas abrirem, você será promovido automaticamente por ordem de chegada.
        </p>
      {/if}

      {#if game.status === 'open'}
        <button
          type="button"
          class="btn btn-danger-outline btn-sm"
          disabled={busy}
          onclick={handleCancel}
        >
          Cancelar minha participação
        </button>
      {/if}
    {:else if game.status === 'open'}
      <h2>Participar da pelada</h2>

      {#if myParticipation?.status === 'cancelled'}
        <div class="alert alert-info">
          Sua inscrição anterior como <strong>{myParticipation.guest_name}</strong> foi cancelada. Você pode entrar novamente abaixo seguindo a disponibilidade atual de vagas.
        </div>
      {/if}

      <p class="muted small">
        Não precisa criar conta — informe apenas seu nome.
      </p>

      <form class="stack" onsubmit={handleJoin}>
        <div class="field">
          <label for="guest-name">Seu nome</label>
          <input
            id="guest-name"
            type="text"
            bind:value={guestName}
            placeholder="Ex: João Silva"
            required
            maxlength="80"
            autocomplete="name"
          />
        </div>
        <button type="submit" class="btn btn-primary btn-full" disabled={busy}>
          {#if busy}
            Enviando...
          {:else if game.spots_available > 0}
            Confirmar presença
          {:else}
            Entrar na lista de espera
          {/if}
        </button>
      </form>
    {:else}
      <div class="alert alert-info" style="margin: 0;">
        Esta pelada está <strong>{gameStatusLabel(game.status).toLowerCase()}</strong> e não aceita mais inscrições.
      </div>
    {/if}
  </section>

  <!-- Public confirmed list -->
  <section class="card">
    <h2>Confirmados ({publicGame.confirmed.length}/{game.max_players})</h2>
    {#if publicGame.confirmed.length === 0}
      <p class="muted" style="margin: 0;">Seja o primeiro a confirmar presença!</p>
    {:else}
      <ul class="list">
        {#each publicGame.confirmed as p, idx (p.id)}
          <li class="list-item" class:list-item-me={myParticipation?.id === p.id}>
            <div>
              <strong>
                {idx + 1}. {p.guest_name}
                {#if myParticipation?.id === p.id}
                  <span class="small muted">(você)</span>
                {/if}
              </strong>
            </div>
            <span class={`badge badge-${p.payment_status}`}>
              {p.payment_status === 'paid' ? 'Pago' : 'Pendente'}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <!-- Public waitlist -->
  <section class="card">
    <h2>Lista de espera ({publicGame.waiting.length})</h2>
    {#if publicGame.waiting.length === 0}
      <p class="muted" style="margin: 0;">Fila de espera vazia.</p>
    {:else}
      <ul class="list">
        {#each publicGame.waiting as p, idx (p.id)}
          <li class="list-item" class:list-item-me={myParticipation?.id === p.id}>
            <div>
              <strong>
                #{idx + 1} {p.guest_name}
                {#if myParticipation?.id === p.id}
                  <span class="small muted">(você)</span>
                {/if}
              </strong>
            </div>
            <span class="badge badge-waiting">Aguardando</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}
