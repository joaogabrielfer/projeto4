<script lang="ts">
  import { cubicOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import GameHero from '../components/GameHero.svelte';
  import Icon from '../components/Icon.svelte';
  import Roster from '../components/Roster.svelte';
  import Waitlist from '../components/Waitlist.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { confirmDialog } from '../lib/confirm.svelte';
  import { formatCurrency, formatDateTime, formatWhen, gameShareUrl } from '../lib/format';
  import { reducedMotion, rise } from '../lib/motion';
  import { router } from '../lib/router.svelte';
  import { toasts } from '../lib/toast.svelte';
  import type { GameStatus, OrganizerParticipantsResponse } from '../lib/types';

  let { gameId }: { gameId: string } = $props();

  let data = $state<OrganizerParticipantsResponse | null>(null);
  let loading = $state(true);
  let refreshing = $state(false);
  let error = $state<string | null>(null);
  let actionBusy = $state(false);
  let copied = $state(false);

  const shareUrl = $derived(data ? gameShareUrl(data.game.share_code) : '');
  const whatsappUrl = $derived.by(() => {
    if (!data) return '';
    const g = data.game;
    const text = `${g.name}, ${formatWhen(g.starts_at).toLowerCase()} em ${g.location_name}. Confirma aqui: ${shareUrl}`;
    return `https://wa.me/?text=${encodeURIComponent(text)}`;
  });

  const received = new Tween(0, { duration: 1000, easing: cubicOut });
  const paidRatio = new Tween(0, { duration: 1000, easing: cubicOut });
  $effect(() => {
    if (!data) return;
    const g = data.game;
    const instant = reducedMotion() ? { duration: 0 } : undefined;
    received.set(g.paid_count * g.price_cents, instant);
    paidRatio.set(g.confirmed_count ? g.paid_count / g.confirmed_count : 0, instant);
  });

  $effect(() => {
    const token = auth.token;
    const id = gameId;
    if (token && id) loadData(token, id);
  });

  async function loadData(token: string, id: string, silent = false) {
    if (silent) refreshing = true;
    else loading = true;
    error = null;
    try {
      data = await api.listGameParticipants(token, id);
    } catch (err) {
      const msg = err instanceof ApiError ? err.message : 'Não foi possível carregar a pelada.';
      if (silent) toasts.error(msg);
      else error = msg;
    } finally {
      loading = false;
      refreshing = false;
    }
  }

  async function copyShareLink() {
    if (!data) return;
    try {
      await navigator.clipboard.writeText(shareUrl);
      copied = true;
      toasts.success('Link copiado. Agora é só mandar no grupo.');
      setTimeout(() => (copied = false), 2000);
    } catch {
      window.prompt('Copie o link da pelada:', shareUrl);
    }
  }

  async function changeStatus(status: GameStatus) {
    const token = auth.token;
    if (!token || !data) return;

    const cancelling = status === 'cancelled';
    const ok = await confirmDialog.ask({
      title: cancelling ? 'Cancelar esta pelada?' : 'Encerrar esta pelada?',
      message: cancelling
        ? 'A página pública passa a mostrar que a pelada foi cancelada e ninguém mais consegue entrar. Isso não pode ser desfeito.'
        : 'Use depois do jogo. A lista fica salva, mas ninguém mais consegue entrar ou desistir. Isso não pode ser desfeito.',
      confirmLabel: cancelling ? 'Cancelar pelada' : 'Encerrar pelada',
      cancelLabel: 'Voltar',
      tone: cancelling ? 'danger' : 'default',
    });
    if (!ok) return;

    actionBusy = true;
    try {
      await api.updateGame(token, data.game.id, { status });
      await loadData(token, data.game.id, true);
      toasts.success(cancelling ? 'Pelada cancelada.' : 'Pelada encerrada.');
    } catch (err) {
      toasts.error(err instanceof ApiError ? err.message : 'Não foi possível atualizar a pelada.');
    } finally {
      actionBusy = false;
    }
  }

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<div class="toolbar">
  <a href="/dashboard" class="btn btn-ghost btn-sm back" onclick={(e) => go(e, '/dashboard')}>
    <Icon name="back" size={17} strokeWidth={2} />
    Minhas peladas
  </a>
  {#if data && data.game.status === 'open'}
    <a
      href="/games/{data.game.id}/edit"
      class="btn btn-secondary btn-sm"
      onclick={(e) => go(e, `/games/${gameId}/edit`)}
    >
      <Icon name="edit" size={15} />
      Editar
    </a>
  {/if}
</div>

{#if error}
  <p class="error" role="alert"><Icon name="alert" size={16} /> {error}</p>
{/if}

{#if loading}
  <div class="stack" aria-busy="true" aria-label="Carregando pelada">
    <div class="skeleton" style="height: 380px; border-radius: var(--r-hero);"></div>
    <div class="skeleton" style="height: 160px;"></div>
  </div>
{:else if data}
  {@const game = data.game}

  <GameHero
    {game}
    names={data.confirmed.map((p) => p.guest_name)}
    {refreshing}
    onrefresh={() => auth.token && loadData(auth.token, gameId, true)}
  />

  <div class="tools">
    {#if game.status === 'open'}
      <section class="card tool" aria-labelledby="share-title" in:rise={{ delay: 120 }}>
        <div class="tool-head">
          <span class="tool-icon tool-icon-blue"><Icon name="share" size={17} /></span>
          <div>
            <h2 id="share-title" class="tool-title">Convide a galera</h2>
            <p class="hint">Quem abrir o link confirma só com o nome.</p>
          </div>
        </div>
        <div class="share">
          <span class="share-url" title={shareUrl}>{shareUrl.replace(/^https?:\/\//, '')}</span>
          <button type="button" class="btn btn-sm {copied ? 'btn-go' : 'btn-primary'}" onclick={copyShareLink}>
            <Icon name={copied ? 'check' : 'copy'} size={15} />
            {copied ? 'Copiado' : 'Copiar'}
          </button>
        </div>
        <div class="share-actions">
          <a class="btn btn-secondary btn-sm" href={whatsappUrl} target="_blank" rel="noopener noreferrer">
            <Icon name="whatsapp" size={16} />
            Enviar no WhatsApp
          </a>
          <a class="btn btn-ghost btn-sm" href="/g/{game.share_code}" onclick={(e) => go(e, `/g/${game.share_code}`)}>
            <Icon name="arrowUpRight" size={15} />
            Ver como jogador
          </a>
        </div>
      </section>
    {/if}

    {#if game.price_cents > 0}
      <section class="card tool" aria-labelledby="pay-title" in:rise={{ delay: 180 }}>
        <div class="tool-head">
          <span class="tool-icon tool-icon-green"><Icon name="wallet" size={17} /></span>
          <div>
            <h2 id="pay-title" class="tool-title">Pagamentos</h2>
            <p class="hint">Simulados, nenhum valor é cobrado.</p>
          </div>
        </div>
        <p class="money">
          <span class="money-in">{formatCurrency(Math.round(received.current))}</span>
          <span class="money-of">de {formatCurrency(game.confirmed_count * game.price_cents)}</span>
        </p>
        <div class="pay-bar" aria-hidden="true">
          <span style="transform: scaleX({paidRatio.current})"></span>
        </div>
        <p class="hint">{game.paid_count} de {game.confirmed_count} confirmados já pagaram</p>
      </section>
    {/if}
  </div>

  <section class="section" aria-labelledby="roster-title">
    <div class="section-head">
      <h2 id="roster-title" class="section-title">
        Confirmados <span class="count">{data.confirmed.length}/{game.max_players}</span>
      </h2>
    </div>
    <Roster players={data.confirmed} capacity={game.max_players} showJoined showPayment={game.price_cents > 0} />
  </section>

  <section class="section" aria-labelledby="queue-title">
    <div class="section-head">
      <h2 id="queue-title" class="section-title">
        Lista de espera <span class="count">{data.waiting.length}</span>
      </h2>
    </div>
    <Waitlist
      players={data.waiting}
      showJoined
      emptyText="Ninguém esperando. Quando as vagas acabarem, novos jogadores entram aqui por ordem de chegada."
    />
  </section>

  {#if data.cancelled.length > 0}
    <details class="section dropouts">
      <summary>
        <span class="section-title">Desistências <span class="count">{data.cancelled.length}</span></span>
        <span class="chev" aria-hidden="true"><Icon name="back" size={16} strokeWidth={2} /></span>
      </summary>
      <ul class="dropout-list">
        {#each data.cancelled as p (p.id)}
          <li>
            <span class="dropout-name">{p.guest_name}</span>
            <span class="dropout-when">Saiu {formatDateTime(p.updated_at)}</span>
          </li>
        {/each}
      </ul>
    </details>
  {/if}

  {#if game.status === 'open'}
    <section class="section danger" aria-labelledby="status-title">
      <div>
        <h2 id="status-title" class="tool-title">Encerrar ou cancelar</h2>
        <p class="hint">
          Encerre depois do jogo para fechar a lista. Cancele se a pelada não vai acontecer: a página pública avisa os jogadores.
        </p>
      </div>
      <div class="danger-actions">
        <button type="button" class="btn btn-secondary btn-sm" disabled={actionBusy} onclick={() => changeStatus('finished')}>
          Encerrar pelada
        </button>
        <button type="button" class="btn btn-danger-ghost btn-sm" disabled={actionBusy} onclick={() => changeStatus('cancelled')}>
          Cancelar pelada
        </button>
      </div>
    </section>
  {/if}
{/if}

<style>
  .back {
    margin-left: -0.75rem;
  }

  .error {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 1rem;
    padding: 0.75rem 1rem;
    border-radius: var(--r-ctl);
    background: var(--stop-soft);
    color: var(--stop-ink);
  }

  .tools {
    display: grid;
    gap: 1rem;
    margin-top: 1rem;
  }

  @media (min-width: 720px) {
    .tools {
      grid-template-columns: 1.25fr 1fr;
    }

    .tools > :only-child {
      grid-column: 1 / -1;
    }
  }

  .tool {
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
    min-width: 0;
  }

  .tool-head {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .tool-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
  }

  .tool-icon-blue {
    background: #eef2ff;
    color: #3b5bdb;
  }

  .tool-icon-green {
    background: var(--go-soft);
    color: var(--go-ink);
  }

  .tool-title {
    font-size: 1.15rem;
    font-weight: 650;
    letter-spacing: -0.02em;
  }

  .share {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.35rem 0.35rem 0.9rem;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--line);
  }

  .share-url {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.9rem;
    color: var(--ink-2);
  }

  .share-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  .money {
    display: flex;
    align-items: baseline;
    gap: 0.45rem;
    flex-wrap: wrap;
  }

  .money-in {
    font-family: var(--font-display);
    font-size: 2.2rem;
    font-weight: 750;
    letter-spacing: -0.04em;
    line-height: 1;
  }

  .money-of {
    color: var(--ink-3);
    font-size: 0.95rem;
  }

  .pay-bar {
    height: 8px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }

  .pay-bar span {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, var(--glow), var(--go));
    transform-origin: left;
  }

  .dropouts summary {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
    list-style: none;
    border-radius: 8px;
    width: fit-content;
  }

  .dropouts summary::-webkit-details-marker {
    display: none;
  }

  .chev {
    display: inline-flex;
    color: var(--ink-3);
    transform: rotate(-90deg);
    transition: transform 0.25s var(--ease-out);
  }

  .dropouts[open] .chev {
    transform: rotate(90deg);
  }

  .dropout-list {
    list-style: none;
    margin: 0.9rem 0 0;
    padding: 0.35rem;
    border-radius: var(--r-card);
    border: 1px solid var(--line);
    background: var(--surface);
  }

  .dropout-list li {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.6rem 0.75rem;
  }

  .dropout-name {
    color: var(--ink-3);
    text-decoration: line-through;
  }

  .dropout-when {
    font-size: 0.8rem;
    color: var(--ink-3);
  }

  .danger {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding: 1.25rem;
    border-radius: var(--r-card);
    border: 1px dashed var(--line-2);
  }

  @media (min-width: 640px) {
    .danger {
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
    }
  }

  .danger .hint {
    margin-top: 0.3rem;
    max-width: 52ch;
  }

  .danger-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    flex: none;
  }
</style>
