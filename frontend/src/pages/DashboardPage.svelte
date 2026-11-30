<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ProgressRing from '../components/ProgressRing.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { formatCurrency, formatDayLabel, formatTime, gameShareUrl, gameStatusLabel, isPast } from '../lib/format';
  import { rise, stagger } from '../lib/motion';
  import { router } from '../lib/router.svelte';
  import { toasts } from '../lib/toast.svelte';
  import type { Game } from '../lib/types';

  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let copiedId = $state<string | null>(null);

  const upcoming = $derived(
    games
      .filter((g) => g.status === 'open' && !isPast(g.starts_at))
      .sort((a, b) => a.starts_at.localeCompare(b.starts_at)),
  );
  const previous = $derived(
    games
      .filter((g) => g.status !== 'open' || isPast(g.starts_at))
      .sort((a, b) => b.starts_at.localeCompare(a.starts_at)),
  );

  const money = $derived.by(() => {
    const paid = games.filter((g) => g.price_cents > 0 && g.status !== 'cancelled');
    return {
      received: paid.reduce((n, g) => n + g.paid_count * g.price_cents, 0),
      pending: paid.reduce((n, g) => n + (g.confirmed_count - g.paid_count) * g.price_cents, 0),
      show: paid.length > 0,
    };
  });

  const greeting = $derived.by(() => {
    const h = new Date().getHours();
    const name = auth.user?.name.trim().split(/\s+/)[0] ?? '';
    const part = h < 5 ? 'Boa noite' : h < 12 ? 'Bom dia' : h < 18 ? 'Boa tarde' : 'Boa noite';
    return name ? `${part}, ${name}` : part;
  });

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

  async function copyLink(e: MouseEvent, game: Game) {
    e.preventDefault();
    e.stopPropagation();
    const url = gameShareUrl(game.share_code);
    try {
      await navigator.clipboard.writeText(url);
      copiedId = game.id;
      toasts.success('Link copiado. Agora é só mandar no grupo.');
      setTimeout(() => {
        if (copiedId === game.id) copiedId = null;
      }, 2000);
    } catch {
      window.prompt('Copie o link da pelada:', url);
    }
  }

  function open(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }

  function spotlight(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    const rect = el.getBoundingClientRect();
    el.style.setProperty('--mx', `${e.clientX - rect.left}px`);
    el.style.setProperty('--my', `${e.clientY - rect.top}px`);
  }
</script>

<div class="page-head">
  <div>
    <h1 class="page-title">{greeting}</h1>
    {#if !loading}
      <p class="page-sub">
        {#if games.length === 0}
          Tudo pronto para a primeira pelada.
        {:else if upcoming.length === 0}
          Nenhuma pelada marcada. Que tal criar a próxima?
        {:else}
          Você tem {upcoming.length === 1 ? '1 pelada marcada' : `${upcoming.length} peladas marcadas`}.
        {/if}
      </p>
    {/if}
  </div>
  {#if games.length > 0}
    <button type="button" class="btn btn-primary" onclick={() => router.navigate('/games/new')}>
      <Icon name="plus" size={17} strokeWidth={2.25} />
      Nova pelada
    </button>
  {/if}
</div>

{#if !loading && money.show}
  <a href="/financeiro" class="money-strip" onclick={(e) => open(e, '/financeiro')} in:rise={{ y: 6 }}>
    <span class="ms-item">
      <span class="ms-dot ms-go"></span>
      <span class="ms-val">{formatCurrency(money.received).replace('Gratuito', 'R$ 0,00')}</span>
      <span class="ms-lbl">recebidos</span>
    </span>
    {#if money.pending > 0}
      <span class="ms-item">
        <span class="ms-dot ms-wait"></span>
        <span class="ms-val">{formatCurrency(money.pending)}</span>
        <span class="ms-lbl">a receber</span>
      </span>
    {/if}
    <span class="ms-cta">Financeiro <Icon name="chevronRight" size={15} strokeWidth={2.25} /></span>
  </a>
{/if}

{#if error}
  <p class="error" role="alert"><Icon name="alert" size={16} /> {error}</p>
{/if}

{#snippet card(game: Game, i: number)}
  {@const full = game.spots_available <= 0}
  <li in:rise={{ delay: stagger(i, 60) }}>
    <a
      href="/games/{game.id}"
      class="game"
      class:game-off={game.status !== 'open'}
      onclick={(e) => open(e, `/games/${game.id}`)}
      onpointermove={spotlight}
    >
      <span class="game-top">
        <span class="when">
          <Icon name="calendar" size={14} />
          {formatDayLabel(game.starts_at)}, {formatTime(game.starts_at)}
        </span>
        {#if game.status !== 'open'}
          <span class="pill pill-{game.status}">{gameStatusLabel(game.status)}</span>
        {/if}
      </span>

      <span class="game-title">{game.name}</span>
      <span class="game-place">
        <Icon name="pin" size={14} />
        {game.location_name}
      </span>

      <span class="game-foot">
        <ProgressRing value={game.confirmed_count} max={game.max_players} size={44} stroke={5} label={false} />
        <span class="fill">
          <span class="fill-main"><strong>{game.confirmed_count}</strong> de {game.max_players} confirmados</span>
          <span class="fill-sub" class:fill-full={full}>
            {#if full}
              Lotada{game.waiting_count > 0 ? `, ${game.waiting_count} na espera` : ''}
            {:else}
              {game.spots_available} {game.spots_available === 1 ? 'vaga livre' : 'vagas livres'}
            {/if}
          </span>
        </span>
        {#if game.price_cents > 0}
          <span class="money">
            <span class="money-val">{formatCurrency(game.paid_count * game.price_cents)}</span>
            <span class="money-sub">recebidos</span>
          </span>
        {/if}
      </span>
    </a>

    {#if game.status === 'open'}
      <button
        type="button"
        class="icon-btn copy"
        class:copied={copiedId === game.id}
        onclick={(e) => copyLink(e, game)}
        aria-label={`Copiar link de convite de ${game.name}`}
        title="Copiar link de convite"
      >
        <Icon name={copiedId === game.id ? 'check' : 'link'} size={17} />
      </button>
    {/if}
  </li>
{/snippet}

{#if loading}
  <div class="grid" aria-busy="true" aria-label="Carregando peladas">
    <div class="skeleton" style="height: 200px;"></div>
    <div class="skeleton" style="height: 200px;"></div>
  </div>
{:else if games.length === 0}
  <section class="empty" in:rise>
    <div class="empty-art" aria-hidden="true">
      <span class="beam"></span>
      <span class="pitch"></span>
      <span class="ball"><Icon name="ball" size={34} strokeWidth={1.5} /></span>
    </div>
    <h2 class="empty-title">Marque sua primeira pelada</h2>
    <p class="empty-text">
      Defina dia, local e vagas. Você recebe um link para mandar no grupo e cada jogador confirma só com o nome.
    </p>
    <button type="button" class="btn btn-primary btn-lg" onclick={() => router.navigate('/games/new')}>
      <Icon name="plus" size={18} strokeWidth={2.25} />
      Criar pelada
    </button>
  </section>
{:else}
  {#if upcoming.length > 0}
    <section aria-labelledby="up-title">
      <h2 id="up-title" class="sr-only">Próximas</h2>
      <ul class="grid">
        {#each upcoming as game, i (game.id)}
          {@render card(game, i)}
        {/each}
        <li in:rise={{ delay: stagger(upcoming.length, 60) }}>
          <a href="/games/new" class="new" onclick={(e) => open(e, '/games/new')}>
            <span class="new-icon"><Icon name="plus" size={20} strokeWidth={2} /></span>
            <span class="new-title">Nova pelada</span>
            <span class="new-sub">Leva menos de um minuto</span>
          </a>
        </li>
      </ul>
    </section>
  {/if}

  {#if previous.length > 0}
    <section class="section" aria-labelledby="prev-title">
      <div class="section-head">
        <h2 id="prev-title" class="section-title">Anteriores <span class="count">{previous.length}</span></h2>
      </div>
      <ul class="grid">
        {#each previous as game, i (game.id)}
          {@render card(game, i)}
        {/each}
      </ul>
    </section>
  {/if}
{/if}

<style>
  .money-strip {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1.25rem;
    margin: -0.5rem 0 1.5rem;
    padding: 0.7rem 0.9rem 0.7rem 1.1rem;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    text-decoration: none;
    color: inherit;
    transition:
      box-shadow 0.2s ease,
      border-color 0.2s ease;
  }

  .money-strip:hover {
    border-color: var(--line-2);
    box-shadow: var(--sh-2);
  }

  .ms-item {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.92rem;
  }

  .ms-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .ms-go {
    background: var(--go);
    box-shadow: 0 0 0 3px var(--go-soft);
  }

  .ms-wait {
    background: var(--wait);
    box-shadow: 0 0 0 3px var(--wait-soft);
  }

  .ms-val {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .ms-lbl {
    color: var(--ink-3);
  }

  .ms-cta {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    font-size: 0.88rem;
    font-weight: 600;
    color: var(--ink-2);
  }

  .ms-cta :global(svg) {
    transition: transform 0.25s var(--ease-spring);
  }

  .money-strip:hover .ms-cta :global(svg) {
    transform: translateX(3px);
  }

  @media (max-width: 480px) {
    .money-strip {
      border-radius: var(--r-card);
    }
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

  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 1rem;
  }

  @media (min-width: 700px) {
    .grid {
      grid-template-columns: 1fr 1fr;
    }
  }

  .grid > li {
    position: relative;
    display: flex;
  }

  .game {
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    padding: 1.15rem 1.25rem 1.2rem;
    border-radius: var(--r-card);
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    text-decoration: none;
    overflow: hidden;
    isolation: isolate;
    transition:
      transform 0.35s var(--ease-out),
      box-shadow 0.35s var(--ease-out),
      border-color 0.25s ease;
  }

  .game::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: radial-gradient(260px circle at var(--mx, 50%) var(--my, 0%), rgba(18, 183, 106, 0.09), transparent 70%);
    opacity: 0;
    transition: opacity 0.3s ease;
  }

  .game:hover {
    transform: translateY(-3px);
    box-shadow: var(--sh-3);
    border-color: var(--line-2);
  }

  .game:hover::before {
    opacity: 1;
  }

  .game-off {
    background: #fbfbfc;
  }

  .game-off .game-title {
    color: var(--ink-2);
  }

  .game-top {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding-right: 2.5rem;
    min-height: 26px;
  }

  .when {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.82rem;
    font-weight: 550;
    color: var(--go-ink);
  }

  .game-off .when {
    color: var(--ink-3);
  }

  .game-title {
    margin-top: 0.25rem;
    font-family: var(--font-display);
    font-size: 1.45rem;
    font-weight: 700;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }

  .game-place {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    font-size: 0.9rem;
    color: var(--ink-2);
  }

  .game-place :global(svg) {
    color: var(--ink-3);
  }

  .game-foot {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-top: 1rem;
    padding-top: 1rem;
    border-top: 1px solid var(--line);
  }

  .fill {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }

  .fill-main {
    font-size: 0.9rem;
    color: var(--ink-2);
  }

  .fill-main strong {
    color: var(--ink);
    font-weight: 650;
  }

  .fill-sub {
    font-size: 0.8rem;
    color: var(--ink-3);
  }

  .fill-full {
    color: var(--wait-ink);
    font-weight: 550;
  }

  .money {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    line-height: 1.3;
  }

  .money-val {
    font-weight: 650;
    font-size: 0.95rem;
  }

  .money-sub {
    font-size: 0.75rem;
    color: var(--ink-3);
  }

  .copy {
    position: absolute;
    top: 0.85rem;
    right: 0.85rem;
    z-index: 2;
    background: var(--surface);
    border-color: var(--line);
  }

  .copied {
    color: var(--go);
    border-color: rgba(18, 183, 106, 0.4);
    animation: copied 0.5s var(--ease-spring);
  }

  @keyframes copied {
    40% {
      transform: scale(1.18);
    }
  }

  .new {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.25rem;
    min-height: 180px;
    border-radius: var(--r-card);
    border: 1.5px dashed var(--line-2);
    color: var(--ink-2);
    text-decoration: none;
    transition:
      border-color 0.25s ease,
      background-color 0.25s ease,
      color 0.25s ease;
  }

  .new:hover {
    border-color: var(--ink-3);
    background: var(--surface);
    color: var(--ink);
  }

  .new-icon {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin-bottom: 0.5rem;
    border-radius: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    transition: transform 0.35s var(--ease-spring);
  }

  .new:hover .new-icon {
    transform: rotate(90deg);
  }

  .new-title {
    font-weight: 600;
  }

  .new-sub {
    font-size: 0.82rem;
    color: var(--ink-3);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 2.5rem 1.25rem 3rem;
    border-radius: var(--r-hero);
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-2);
  }

  .empty-art {
    position: relative;
    overflow: hidden;
    width: 100%;
    max-width: 360px;
    height: 150px;
    margin-bottom: 1.75rem;
    border-radius: 22px;
    background: linear-gradient(180deg, var(--night-2), var(--night));
  }

  .empty-art .beam {
    position: absolute;
    left: 50%;
    top: -20%;
    width: 70%;
    height: 140%;
    transform: translateX(-50%);
    background: linear-gradient(180deg, rgba(200, 225, 255, 0.3), transparent 75%);
    clip-path: polygon(42% 0, 58% 0, 100% 100%, 0 100%);
    filter: blur(10px);
  }

  .empty-art .pitch {
    position: absolute;
    left: -30%;
    right: -30%;
    bottom: -20%;
    height: 80%;
    background-image:
      linear-gradient(rgba(124, 231, 181, 0.2) 1px, transparent 1px),
      linear-gradient(90deg, rgba(124, 231, 181, 0.2) 1px, transparent 1px);
    background-size: 36px 36px;
    transform: perspective(260px) rotateX(58deg);
    transform-origin: bottom;
    mask-image: linear-gradient(to top, #000, transparent);
    -webkit-mask-image: linear-gradient(to top, #000, transparent);
  }

  .empty-art .ball {
    position: absolute;
    left: 50%;
    bottom: 26px;
    color: #fff;
    transform: translateX(-50%);
    animation: bounce 1.6s cubic-bezier(0.5, 0, 0.5, 1) infinite;
    filter: drop-shadow(0 6px 10px rgba(124, 231, 181, 0.4));
  }

  @keyframes bounce {
    0%,
    100% {
      transform: translate(-50%, 0);
    }
    50% {
      transform: translate(-50%, -34px);
    }
  }

  .empty-title {
    font-size: clamp(1.8rem, 6vw, 2.4rem);
  }

  .empty-text {
    margin: 0.75rem 0 1.75rem;
    max-width: 44ch;
    color: var(--ink-2);
  }
</style>
