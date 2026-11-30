<script lang="ts">
  import Avatar from '../components/Avatar.svelte';
  import GameHero from '../components/GameHero.svelte';
  import Icon from '../components/Icon.svelte';
  import Roster from '../components/Roster.svelte';
  import Waitlist from '../components/Waitlist.svelte';
  import { api, ApiError } from '../lib/api';
  import { celebrate } from '../lib/celebrate.svelte';
  import { confirmDialog } from '../lib/confirm.svelte';
  import { formatCurrency } from '../lib/format';
  import { rise } from '../lib/motion';
  import { clearGuestToken, getGuestToken, setGuestToken } from '../lib/storage';
  import { router } from '../lib/router.svelte';
  import { toasts } from '../lib/toast.svelte';
  import type { Participant, PublicGameResponse } from '../lib/types';

  let { shareCode }: { shareCode: string } = $props();

  let publicGame = $state<PublicGameResponse | null>(null);
  let myParticipation = $state<Participant | null>(null);
  let guestToken = $state<string | null>(null);

  let guestName = $state('');
  let loading = $state(true);
  let refreshing = $state(false);
  let busy = $state(false);
  let loadError = $state<string | null>(null);

  const isActive = $derived(
    myParticipation !== null &&
      (myParticipation.status === 'confirmed' || myParticipation.status === 'waiting'),
  );
  const myId = $derived(isActive ? (myParticipation?.id ?? null) : null);
  const spotNumber = $derived.by(() => {
    if (!publicGame || !myId) return null;
    const idx = publicGame.confirmed.findIndex((p) => p.id === myId);
    return idx >= 0 ? idx + 1 : null;
  });
  const panelState = $derived(
    isActive ? myParticipation!.status : publicGame?.game.status === 'open' ? 'join' : 'closed',
  );

  $effect(() => {
    const code = shareCode;
    loadAll(code);
  });

  async function loadAll(code: string) {
    loading = true;
    loadError = null;
    try {
      publicGame = await api.getPublicGame(code);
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
      loadError =
        err instanceof ApiError && err.status !== 404
          ? err.message
          : 'Não encontramos essa pelada. Confira o link com quem organizou.';
      publicGame = null;
    } finally {
      loading = false;
    }
  }

  async function refresh() {
    refreshing = true;
    try {
      publicGame = await api.getPublicGame(shareCode);
      if (guestToken) {
        myParticipation = await api
          .getMyParticipation(shareCode, guestToken)
          .catch(() => myParticipation);
      }
    } catch (err) {
      toasts.error(err instanceof ApiError ? err.message : 'Não foi possível atualizar a lista.');
    } finally {
      refreshing = false;
    }
  }

  async function handleJoin(e: SubmitEvent) {
    e.preventDefault();
    if (!publicGame) return;
    busy = true;

    try {
      const res = await api.joinGame(shareCode, guestName.trim(), guestToken);
      if (res.guest_token) {
        setGuestToken(shareCode, res.guest_token);
        guestToken = res.guest_token;
      }
      myParticipation = res.participant;
      guestName = '';
      publicGame = await api.getPublicGame(shareCode);

      if (res.recovered) {
        toasts.push('Encontramos sua inscrição feita neste aparelho.', 'info');
      } else if (res.participant.status === 'confirmed') {
        toasts.success('Presença confirmada. Bom jogo!');
        celebrate.fire();
      } else {
        toasts.push('As vagas acabaram, então você entrou na lista de espera.', 'info');
      }
    } catch (err) {
      toasts.error(err instanceof ApiError ? err.message : 'Não foi possível entrar na pelada.');
    } finally {
      busy = false;
    }
  }

  async function handlePayment() {
    if (!guestToken) return;
    busy = true;
    try {
      myParticipation = await api.mockPayment(shareCode, guestToken);
      publicGame = await api.getPublicGame(shareCode);
      toasts.success('Pagamento confirmado.');
      celebrate.fire();
    } catch (err) {
      toasts.error(err instanceof ApiError ? err.message : 'Não foi possível registrar o pagamento.');
    } finally {
      busy = false;
    }
  }

  async function handleCancel() {
    if (!guestToken || !myParticipation) return;
    const waiting = myParticipation.status === 'waiting';
    const ok = await confirmDialog.ask({
      title: waiting ? 'Sair da lista de espera?' : 'Desistir da vaga?',
      message: waiting
        ? 'Você perde sua posição na fila. Se mudar de ideia, entra de novo no fim da lista.'
        : 'Sua vaga passa para o primeiro da lista de espera. Se mudar de ideia, você entra de novo conforme as vagas disponíveis.',
      confirmLabel: waiting ? 'Sair da lista' : 'Desistir da vaga',
      cancelLabel: 'Continuar na pelada',
      tone: 'danger',
    });
    if (!ok) return;

    busy = true;
    try {
      const res = await api.cancelMyParticipation(shareCode, guestToken);
      myParticipation = res.participant;
      publicGame = await api.getPublicGame(shareCode);
      toasts.push(waiting ? 'Você saiu da lista de espera.' : 'Você desistiu da vaga.', 'info');
    } catch (err) {
      toasts.error(err instanceof ApiError ? err.message : 'Não foi possível cancelar sua participação.');
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head>
  {#if publicGame}
    <title>{publicGame.game.name} · Pelada</title>
  {/if}
</svelte:head>

{#if loading}
  <div class="stack" aria-busy="true" aria-label="Carregando pelada">
    <div class="skeleton" style="height: 380px; border-radius: var(--r-hero);"></div>
    <div class="skeleton" style="height: 150px;"></div>
    <div class="skeleton" style="height: 260px;"></div>
  </div>
{:else if loadError || !publicGame}
  <div class="missing">
    <span class="missing-icon"><Icon name="ball" size={32} strokeWidth={1.5} /></span>
    <h1 class="page-title">Pelada não encontrada</h1>
    <p class="page-sub">{loadError}</p>
  </div>
{:else}
  {@const game = publicGame.game}

  <GameHero {game} names={publicGame.confirmed.map((p) => p.guest_name)} onrefresh={refresh} {refreshing} overlap />

  <section class="card join" aria-labelledby="join-title">
    {#key panelState}
      <div class="join-body" in:rise={{ y: 8, duration: 360 }}>
        {#if isActive && myParticipation}
          {@const confirmed = myParticipation.status === 'confirmed'}
          <div class="ticket">
            <div class="ticket-avatar">
              <Avatar name={myParticipation.guest_name} size={56} />
              <span class="badge" class:badge-wait={!confirmed}>
                {#if confirmed}
                  <Icon name="check" size={13} strokeWidth={3} />
                {:else}
                  {myParticipation.waitlist_position}
                {/if}
              </span>
            </div>
            <div class="ticket-text">
              <h2 id="join-title" class="join-title">
                {confirmed ? 'Presença confirmada' : `${myParticipation.waitlist_position}º na lista de espera`}
              </h2>
              <p class="muted">
                {#if confirmed}
                  <strong>{myParticipation.guest_name}</strong>{#if spotNumber}, vaga {spotNumber} de {game.max_players}{/if}.
                {:else}
                  Se alguém desistir, <strong>{myParticipation.guest_name}</strong> entra automaticamente.
                {/if}
              </p>
            </div>
          </div>

          {#if confirmed && game.price_cents > 0}
            {#if myParticipation.payment_status === 'paid'}
              <div class="paid" in:rise={{ y: 6 }}>
                <span class="paid-icon"><Icon name="check" size={16} strokeWidth={2.75} /></span>
                <div>
                  <p class="paid-title">Pagamento confirmado</p>
                  <p class="hint">{formatCurrency(game.price_cents)} registrado para o organizador.</p>
                </div>
              </div>
            {:else if game.status === 'open'}
              <div class="pay">
                <div class="pay-info">
                  <p class="pay-label">Falta pagar</p>
                  <p class="pay-amount">{formatCurrency(game.price_cents)}</p>
                </div>
                <button type="button" class="btn btn-go btn-lg" disabled={busy} onclick={handlePayment}>
                  {#if busy}<span class="spinner" aria-hidden="true"></span>{:else}<Icon name="wallet" size={18} />{/if}
                  Pagar agora
                </button>
              </div>
              <p class="hint sim">Simulação — nenhum valor será cobrado.</p>
            {/if}
          {/if}

          {#if game.status === 'open'}
            <div class="ticket-foot">
              <button type="button" class="btn btn-danger-ghost btn-sm" disabled={busy} onclick={handleCancel}>
                {confirmed ? 'Desistir da vaga' : 'Sair da lista de espera'}
              </button>
            </div>
          {/if}
        {:else if game.status === 'open'}
          {@const hasSpot = game.spots_available > 0}
          <div class="join-head">
            <h2 id="join-title" class="join-title">{hasSpot ? 'Bora jogar?' : 'Lotou, mas ainda dá'}</h2>
            <p class="muted">
              {#if myParticipation?.status === 'cancelled'}
                Você tinha desistido como <strong>{myParticipation.guest_name}</strong>. Pode entrar de novo conforme as vagas atuais.
              {:else if hasSpot}
                Coloque seu nome para garantir a vaga. Sem cadastro, sem app.
              {:else}
                Entre na lista de espera. Se alguém desistir, você sobe automaticamente.
              {/if}
            </p>
          </div>

          <form class="join-form" onsubmit={handleJoin}>
            <label for="guest-name" class="sr-only">Seu nome</label>
            <div class="input-wrap">
              <span class="input-avatar" aria-hidden="true">
                {#if guestName.trim()}
                  <Avatar name={guestName} size={30} />
                {:else}
                  <span class="input-avatar-empty"><Icon name="users" size={15} /></span>
                {/if}
              </span>
              <input
                id="guest-name"
                class="input join-input"
                type="text"
                bind:value={guestName}
                placeholder="Seu nome"
                required
                maxlength="80"
                autocomplete="name"
                enterkeyhint="go"
              />
            </div>
            <button type="submit" class="btn btn-lg {hasSpot ? 'btn-primary' : 'btn-secondary'}" disabled={busy}>
              {#if busy}<span class="spinner" aria-hidden="true"></span>{/if}
              {hasSpot ? 'Confirmar presença' : 'Entrar na lista de espera'}
            </button>
          </form>
        {:else}
          <h2 id="join-title" class="join-title">
            {game.status === 'cancelled' ? 'Esta pelada foi cancelada' : 'Esta pelada já aconteceu'}
          </h2>
          <p class="muted">As inscrições estão fechadas. Fale com quem organizou se tiver dúvidas.</p>
        {/if}
      </div>
    {/key}
  </section>

  {#if game.description}
    <section class="note" aria-label="Recado do organizador">
      <span class="note-icon"><Icon name="sparkle" size={15} /></span>
      <div>
        <p class="note-label">Recado do organizador</p>
        <p class="note-text">{game.description}</p>
      </div>
    </section>
  {/if}

  <section class="section" aria-labelledby="roster-title">
    <div class="section-head">
      <h2 id="roster-title" class="section-title">
        Confirmados <span class="count">{publicGame.confirmed.length}/{game.max_players}</span>
      </h2>
    </div>
    <Roster
      players={publicGame.confirmed}
      capacity={game.max_players}
      meId={myId}
      showPayment={game.price_cents > 0}
    />
  </section>

  <section class="section" aria-labelledby="queue-title">
    <div class="section-head">
      <h2 id="queue-title" class="section-title">
        Lista de espera <span class="count">{publicGame.waiting.length}</span>
      </h2>
    </div>
    <Waitlist
      players={publicGame.waiting}
      meId={myId}
      emptyText={game.spots_available > 0
        ? 'Ninguém esperando. Ainda tem vaga.'
        : 'Ninguém na fila ainda.'}
    />
  </section>

  <p class="footer">
    Organizado com <strong>pelada</strong>.
    <a
      href="/"
      onclick={(e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
        e.preventDefault();
        router.navigate('/');
      }}>Organize a sua, é grátis</a
    >
  </p>
{/if}

<style>
  .missing {
    padding: 3rem 0;
  }

  .missing-icon {
    display: inline-grid;
    place-items: center;
    width: 64px;
    height: 64px;
    margin-bottom: 1.25rem;
    border-radius: 20px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-2);
    color: var(--ink-2);
  }

  .join {
    position: relative;
    z-index: 1;
    margin: -1.5rem 0.6rem 0;
    box-shadow: var(--sh-3);
    border-color: rgba(13, 20, 36, 0.06);
  }

  @media (min-width: 640px) {
    .join {
      margin: -1.75rem 1.5rem 0;
    }
  }

  .join-body {
    display: flex;
    flex-direction: column;
    gap: 1.1rem;
  }

  .join-head {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .join-title {
    font-size: 1.6rem;
    font-weight: 700;
  }

  .join-form {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }

  @media (min-width: 560px) {
    .join-form {
      flex-direction: row;
    }

    .input-wrap {
      flex: 1;
    }
  }

  .input-wrap {
    position: relative;
  }

  .input-avatar {
    position: absolute;
    left: 10px;
    top: 50%;
    transform: translateY(-50%);
    line-height: 0;
    pointer-events: none;
  }

  .input-avatar-empty {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--surface-2);
    color: var(--ink-3);
  }

  .join-input {
    min-height: 50px;
    padding-left: 50px;
    font-size: 1.02rem;
    border-radius: 999px;
  }

  .ticket {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .ticket-avatar {
    position: relative;
    flex: none;
    animation: ticket-pop 0.6s var(--ease-spring);
  }

  @keyframes ticket-pop {
    from {
      transform: scale(0.6);
      opacity: 0;
    }
  }

  .badge {
    position: absolute;
    right: -3px;
    bottom: -3px;
    display: grid;
    place-items: center;
    min-width: 24px;
    height: 24px;
    padding: 0 0.3rem;
    border-radius: 999px;
    background: var(--go);
    color: #fff;
    font-size: 0.75rem;
    font-weight: 700;
    box-shadow: 0 0 0 3px var(--surface);
  }

  .badge-wait {
    background: var(--wait);
  }

  .ticket-text {
    min-width: 0;
  }

  .ticket-text .muted {
    margin-top: 0.2rem;
  }

  .pay {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 0.9rem 0.9rem 0.9rem 1.1rem;
    border-radius: 18px;
    background: var(--surface-2);
  }

  .pay-label {
    font-size: 0.8rem;
    color: var(--ink-3);
    font-weight: 500;
  }

  .pay-amount {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.6rem;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }

  .sim {
    margin-top: -0.6rem;
    text-align: center;
  }

  .paid {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.9rem 1rem;
    border-radius: 18px;
    background: var(--go-soft);
  }

  .paid-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: var(--go);
    color: #fff;
  }

  .paid-title {
    font-weight: 600;
    color: var(--go-ink);
  }

  .ticket-foot {
    display: flex;
    justify-content: flex-end;
    margin: -0.35rem -0.5rem -0.5rem 0;
  }

  .note {
    display: flex;
    gap: 0.75rem;
    margin-top: 1rem;
    padding: 1rem 1.1rem;
    border-radius: var(--r-card);
    background: var(--surface);
    border: 1px solid var(--line);
  }

  .note-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 10px;
    background: #eef2ff;
    color: #3b5bdb;
  }

  .note-label {
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ink-3);
  }

  .note-text {
    margin-top: 0.15rem;
    white-space: pre-line;
  }

  .footer {
    margin-top: 3rem;
    text-align: center;
    font-size: 0.85rem;
    color: var(--ink-3);
  }

  .footer a {
    color: var(--go-ink);
    font-weight: 550;
    text-underline-offset: 3px;
  }

  .footer strong {
    font-family: var(--font-display);
    letter-spacing: -0.03em;
    color: var(--ink-2);
  }
</style>
