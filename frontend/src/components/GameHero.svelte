<script lang="ts">
  import type { Snippet } from 'svelte';
  import { formatCurrency, formatWhen, gameStatusLabel } from '../lib/format';
  import { downloadCalendarEvent, mapsUrl } from '../lib/links';
  import { toasts } from '../lib/toast.svelte';
  import type { Game } from '../lib/types';
  import AvatarStack from './AvatarStack.svelte';
  import Icon from './Icon.svelte';
  import ProgressRing from './ProgressRing.svelte';

  let {
    game,
    names = [],
    onrefresh,
    refreshing = false,
    overlap = false,
    children,
  }: {
    game: Game;
    names?: string[];
    onrefresh?: () => void;
    refreshing?: boolean;
    overlap?: boolean;
    children?: Snippet;
  } = $props();

  const full = $derived(game.spots_available <= 0);
  const open = $derived(game.status === 'open');

  const summary = $derived.by(() => {
    const n = game.confirmed_count;
    if (n === 0) return 'Ninguém confirmou ainda';
    const first = names.slice(0, 2).map((x) => x.trim().split(/\s+/)[0]);
    if (first.length === 0) return `${n} confirmados`;
    if (n === 1) return `${first[0]} confirmou`;
    if (n === 2 && first.length === 2) return `${first[0]} e ${first[1]} confirmaram`;
    return `${first.join(', ')} e mais ${n - first.length} confirmados`;
  });

  const spotsNote = $derived.by(() => {
    if (!full) return game.spots_available === 1 ? 'Última vaga!' : `${game.spots_available} vagas livres`;
    return game.waiting_count > 0 ? `Lotada, ${game.waiting_count} na espera` : 'Lotada';
  });
</script>

<section class="hero" class:hero-off={!open} class:overlap>
  <div class="lights" aria-hidden="true">
    <span class="lamp lamp-l"></span>
    <span class="lamp lamp-r"></span>
    <span class="beam beam-l"></span>
    <span class="beam beam-r"></span>
    <span class="pitch"></span>
  </div>

  <div class="inner">
    <div class="top">
      <div class="top-left">
        {#if open}
          <span class="live"><span class="live-dot"></span>Inscrições abertas</span>
        {:else}
          <span class="live live-{game.status}">{gameStatusLabel(game.status)}</span>
        {/if}
        <span class="tag">{game.sport}</span>
        <span class="tag">{game.format}</span>
      </div>
      {#if onrefresh}
        <button
          type="button"
          class="refresh"
          class:spinning={refreshing}
          onclick={onrefresh}
          aria-label="Atualizar"
          title="Atualizar"
        >
          <Icon name="refresh" size={17} />
        </button>
      {/if}
    </div>

    <h1 class="title">{game.name}</h1>

    <ul class="facts">
      <li>
        {#if open}
          <button
            type="button"
            class="fact fact-link"
            title="Adicionar à agenda"
            onclick={() => {
              downloadCalendarEvent(game);
              toasts.success('Evento baixado. Abra o arquivo para salvar na agenda.');
            }}
          >
            <Icon name="calendar" size={16} />
            <span class="sr-only">Quando:</span>
            <span class="fact-text">{formatWhen(game.starts_at)}</span>
            <span class="fact-cta"><Icon name="plus" size={12} strokeWidth={2.5} />Agenda</span>
          </button>
        {:else}
          <span class="fact">
            <Icon name="calendar" size={16} />
            <span class="sr-only">Quando:</span>
            {formatWhen(game.starts_at)}
          </span>
        {/if}
      </li>
      <li>
        <a class="fact fact-link" href={mapsUrl(game)} target="_blank" rel="noopener noreferrer" title="Abrir no mapa">
          <Icon name="pin" size={16} />
          <span class="sr-only">Onde:</span>
          <span class="fact-text">
            {game.location_name}{#if game.location_address}<span class="fact-sub">, {game.location_address}</span>{/if}
          </span>
          <span class="fact-cta"><Icon name="arrowUpRight" size={12} strokeWidth={2.5} />Mapa</span>
        </a>
      </li>
      <li>
        <span class="fact">
          <Icon name="wallet" size={16} />
          <span class="sr-only">Valor:</span>
          {formatCurrency(game.price_cents)}{#if game.price_cents > 0}<span class="fact-sub">&nbsp;por pessoa</span>{/if}
        </span>
      </li>
    </ul>

    <div class="board">
      <ProgressRing value={game.confirmed_count} max={game.max_players} size={104} stroke={9} tone="dark" />
      <div class="board-text">
        <p class="spots" class:spots-full={full}>{spotsNote}</p>
        <p class="summary">{summary}</p>
        {#if names.length > 0}
          <div class="faces">
            <AvatarStack {names} max={6} size={30} ringColor="#10204a" />
          </div>
        {/if}
      </div>
    </div>

    {#if children}
      <div class="actions">{@render children()}</div>
    {/if}
  </div>
</section>

<style>
  .hero {
    position: relative;
    overflow: hidden;
    isolation: isolate;
    border-radius: var(--r-hero);
    color: #fff;
    background:
      radial-gradient(120% 80% at 50% 0%, #1b3170 0%, transparent 60%),
      linear-gradient(180deg, var(--night-2) 0%, var(--night) 100%);
    box-shadow:
      0 0 0 1px rgba(255, 255, 255, 0.06) inset,
      0 30px 60px -30px rgba(10, 21, 48, 0.7);
    animation: hero-in 0.7s var(--ease-out) both;
  }

  .hero-off {
    filter: grayscale(0.6);
  }

  @keyframes hero-in {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.985);
    }
  }

  /* ---------- floodlights ---------- */
  .lights {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
  }

  .lamp {
    position: absolute;
    top: -40px;
    width: 160px;
    height: 120px;
    border-radius: 50%;
    background: radial-gradient(closest-side, rgba(220, 238, 255, 0.55), transparent);
    filter: blur(6px);
    animation: flicker 6s ease-in-out infinite;
  }

  .lamp-l {
    left: -40px;
  }

  .lamp-r {
    right: -40px;
    animation-delay: -3s;
  }

  .beam {
    position: absolute;
    top: -10%;
    width: 70%;
    height: 130%;
    background: linear-gradient(180deg, rgba(200, 225, 255, 0.22) 0%, rgba(200, 225, 255, 0.05) 55%, transparent 80%);
    filter: blur(14px);
    transform-origin: top center;
    mix-blend-mode: screen;
  }

  .beam-l {
    left: -18%;
    clip-path: polygon(20% 0, 34% 0, 100% 100%, 0 100%);
    animation: sway-l 11s ease-in-out infinite alternate;
  }

  .beam-r {
    right: -18%;
    clip-path: polygon(66% 0, 80% 0, 100% 100%, 0 100%);
    animation: sway-r 13s ease-in-out infinite alternate;
  }

  @keyframes sway-l {
    from {
      transform: rotate(-7deg);
    }
    to {
      transform: rotate(5deg);
    }
  }

  @keyframes sway-r {
    from {
      transform: rotate(6deg);
    }
    to {
      transform: rotate(-5deg);
    }
  }

  @keyframes flicker {
    0%,
    100% {
      opacity: 0.85;
    }
    50% {
      opacity: 1;
    }
  }

  .pitch {
    position: absolute;
    left: -25%;
    right: -25%;
    bottom: -10%;
    height: 70%;
    background-image:
      linear-gradient(rgba(124, 231, 181, 0.16) 1px, transparent 1px),
      linear-gradient(90deg, rgba(124, 231, 181, 0.16) 1px, transparent 1px);
    background-size: 56px 56px;
    transform: perspective(380px) rotateX(58deg);
    transform-origin: bottom center;
    mask-image: linear-gradient(to top, #000 10%, transparent 85%);
    -webkit-mask-image: linear-gradient(to top, #000 10%, transparent 85%);
    animation: pitch-roll 18s linear infinite;
  }

  @keyframes pitch-roll {
    to {
      background-position: 0 56px;
    }
  }

  /* ---------- content ---------- */
  .inner {
    position: relative;
    padding: 1.15rem 1.15rem 1.35rem;
  }

  @media (min-width: 640px) {
    .inner {
      padding: 1.75rem 2rem 2rem;
    }
  }

  .overlap .inner {
    padding-bottom: 3rem;
  }

  @media (min-width: 640px) {
    .overlap .inner {
      padding-bottom: 3.75rem;
    }
  }

  .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .top-left {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  .live,
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    height: 28px;
    padding: 0 0.7rem;
    border-radius: 999px;
    font-size: 0.8rem;
    font-weight: 550;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(8px);
    color: rgba(255, 255, 255, 0.88);
  }

  .live {
    color: var(--glow);
    background: rgba(18, 183, 106, 0.14);
    box-shadow: inset 0 0 0 1px rgba(124, 231, 181, 0.3);
  }

  .live-cancelled {
    color: #ffb4b0;
    background: rgba(229, 72, 77, 0.18);
    box-shadow: inset 0 0 0 1px rgba(255, 180, 176, 0.3);
  }

  .live-finished {
    color: rgba(255, 255, 255, 0.85);
    background: rgba(255, 255, 255, 0.1);
  }

  .live-dot {
    position: relative;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--glow);
  }

  .live-dot::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: var(--glow);
    animation: ping 1.8s cubic-bezier(0, 0, 0.2, 1) infinite;
  }

  @keyframes ping {
    75%,
    100% {
      transform: scale(2.6);
      opacity: 0;
    }
  }

  .refresh {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border: none;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    color: #fff;
    cursor: pointer;
    transition:
      background-color 0.2s ease,
      transform 0.2s var(--ease-out);
  }

  .refresh:hover {
    background: rgba(255, 255, 255, 0.16);
  }

  .refresh:active {
    transform: scale(0.92);
  }

  .refresh:focus-visible {
    outline-color: #fff;
  }

  .spinning :global(svg) {
    animation: spin 0.8s linear infinite;
  }

  .title {
    margin-top: 1.4rem;
    font-size: clamp(2.4rem, 9vw, 4rem);
    font-weight: 750;
    line-height: 0.98;
    letter-spacing: -0.04em;
    text-wrap: balance;
    max-width: 18ch;
    background: linear-gradient(180deg, #fff 30%, rgba(255, 255, 255, 0.72));
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .facts {
    list-style: none;
    margin: 1.1rem 0 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 1.25rem;
  }

  .fact {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    min-width: 0;
    font-size: 0.95rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.92);
  }

  .facts li {
    min-width: 0;
  }

  .fact-link {
    font: inherit;
    font-size: 0.95rem;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.92);
    background: none;
    border: 0;
    padding: 0.2rem 0;
    margin: -0.2rem 0;
    text-align: left;
    text-decoration: none;
    cursor: pointer;
    border-radius: 8px;
  }

  .fact-link .fact-text {
    background: linear-gradient(currentColor, currentColor) 0 100% / 0 1px no-repeat;
    transition: background-size 0.3s var(--ease-out);
  }

  .fact-link:hover .fact-text {
    background-size: 100% 1px;
  }

  .fact-cta {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    flex: none;
    font-size: 0.7rem;
    font-weight: 600;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    padding: 0.15rem 0.45rem 0.15rem 0.35rem;
    border-radius: 999px;
    color: var(--glow);
    background: rgba(124, 231, 181, 0.12);
    transition:
      background-color 0.2s ease,
      transform 0.3s var(--ease-spring);
  }

  .fact-cta :global(svg) {
    color: inherit;
  }

  .fact-link:hover .fact-cta {
    background: rgba(124, 231, 181, 0.22);
    transform: translateX(2px);
  }

  .fact-link:focus-visible {
    outline: 2px solid var(--glow);
    outline-offset: 3px;
  }

  .fact :global(svg) {
    flex: none;
    color: var(--glow);
  }

  .fact-text {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .fact-sub {
    color: rgba(255, 255, 255, 0.55);
    font-weight: 400;
  }

  .board {
    display: flex;
    align-items: center;
    gap: 1.25rem;
    margin-top: 1.6rem;
    padding: 1rem;
    border-radius: 20px;
    background: rgba(255, 255, 255, 0.05);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.09);
    backdrop-filter: blur(10px);
  }

  @media (min-width: 640px) {
    .board {
      padding: 1.1rem 1.4rem;
      gap: 1.6rem;
    }
  }

  .board-text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .spots {
    font-family: var(--font-display);
    font-size: 1.35rem;
    font-weight: 650;
    letter-spacing: -0.02em;
    color: var(--glow);
  }

  .spots-full {
    color: #fdb022;
  }

  .summary {
    font-size: 0.9rem;
    color: rgba(255, 255, 255, 0.68);
  }

  .faces {
    margin-top: 0.45rem;
    color: #fff;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 1.25rem;
  }
</style>
