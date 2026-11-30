<script lang="ts">
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';
  import Avatar from '../components/Avatar.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { formatCurrency, formatDayLabel, isPast } from '../lib/format';
  import { reducedMotion, rise, stagger } from '../lib/motion';
  import { router } from '../lib/router.svelte';
  import type { Game, Participant } from '../lib/types';

  let games = $state<Game[]>([]);
  let owing = $state<{ game: Game; people: Participant[] }[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let filter = $state<'all' | 'open' | 'past'>('all');

  const paidGames = $derived(games.filter((g) => g.price_cents > 0 && g.status !== 'cancelled'));

  const totals = $derived.by(() => {
    let received = 0;
    let pending = 0;
    let paid = 0;
    let due = 0;
    for (const g of paidGames) {
      received += g.paid_count * g.price_cents;
      pending += (g.confirmed_count - g.paid_count) * g.price_cents;
      paid += g.paid_count;
      due += g.confirmed_count;
    }
    return { received, pending, rate: due ? paid / due : 0, paid, due };
  });

  const rows = $derived(
    paidGames
      .filter((g) => {
        if (filter === 'open') return g.status === 'open' && !isPast(g.starts_at);
        if (filter === 'past') return g.status !== 'open' || isPast(g.starts_at);
        return true;
      })
      .sort((a, b) => new Date(b.starts_at).getTime() - new Date(a.starts_at).getTime()),
  );

  const tReceived = new Tween(0, { duration: 1200, easing: cubicOut });
  const tPending = new Tween(0, { duration: 1200, easing: cubicOut });
  const tRate = new Tween(0, { duration: 1200, easing: cubicOut });

  $effect(() => {
    const t = totals;
    const o = reducedMotion() ? { duration: 0 } : undefined;
    tReceived.set(t.received, o);
    tPending.set(t.pending, o);
    tRate.set(t.rate, o);
  });

  $effect(() => {
    const token = auth.token;
    if (token) load(token);
  });

  async function load(token: string) {
    loading = true;
    error = null;
    try {
      games = await api.listMyGames(token);
      // Names of who still owes, only for open paid games (one request each).
      const open = games.filter((g) => g.status === 'open' && g.price_cents > 0 && g.paid_count < g.confirmed_count);
      const details = await Promise.all(open.map((g) => api.listGameParticipants(token, g.id)));
      owing = details
        .map((d) => ({ game: d.game, people: d.confirmed.filter((p) => p.payment_status === 'pending') }))
        .filter((x) => x.people.length > 0);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível carregar o financeiro.';
    } finally {
      loading = false;
    }
  }

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }

  const brl = (c: number) => formatCurrency(Math.round(c)).replace('Gratuito', 'R$ 0,00');
</script>

<svelte:head>
  <title>Financeiro · Pelada</title>
</svelte:head>

<div class="page-head">
  <div>
    <h1 class="page-title">Financeiro</h1>
    <p class="page-sub">Quanto entrou, quanto falta e quem ainda não acertou.</p>
  </div>
</div>

{#if error}
  <p class="error" role="alert"><Icon name="alert" size={16} /> {error}</p>
{/if}

<section class="summary">
  <div class="big">
    <div class="big-glow" aria-hidden="true"></div>
    <p class="big-label">Total recebido</p>
    <p class="big-value">{brl(tReceived.current)}</p>
    <div class="meter" aria-hidden="true">
      <span class="meter-fill" style="transform: scaleX({tRate.current});"></span>
    </div>
    <p class="big-foot">
      <strong>{Math.round(tRate.current * 100)}%</strong> das presenças pagas
      <span class="muted">({totals.paid} de {totals.due})</span>
    </p>
  </div>
  <div class="side">
    <div class="mini">
      <span class="mini-icon wait"><Icon name="clock" size={18} /></span>
      <span class="mini-text">
        <span class="mini-label">A receber</span>
        <span class="mini-value">{brl(tPending.current)}</span>
      </span>
    </div>
    <div class="mini">
      <span class="mini-icon go"><Icon name="ball" size={18} /></span>
      <span class="mini-text">
        <span class="mini-label">Peladas pagas</span>
        <span class="mini-value">{paidGames.length}</span>
      </span>
    </div>
  </div>
</section>

{#if owing.length > 0}
  <section class="section">
    <div class="section-head">
      <h2 class="section-title">Falta pagar <span class="count">{owing.reduce((n, o) => n + o.people.length, 0)}</span></h2>
    </div>
    <div class="owing">
      {#each owing as o, i (o.game.id)}
        <a href="/games/{o.game.id}" class="owe card" onclick={(e) => go(e, `/games/${o.game.id}`)} in:rise={{ delay: stagger(i, 60) }}>
          <span class="owe-head">
            <span class="owe-name">{o.game.name}</span>
            <span class="owe-amount">{brl(o.people.length * o.game.price_cents)}</span>
          </span>
          <span class="owe-when">{formatDayLabel(o.game.starts_at)}</span>
          <span class="chips">
            {#each o.people.slice(0, 6) as p (p.id)}
              <span class="chip"><Avatar name={p.guest_name} size={22} />{p.guest_name.split(/\s+/)[0]}</span>
            {/each}
            {#if o.people.length > 6}<span class="chip chip-more">+{o.people.length - 6}</span>{/if}
          </span>
        </a>
      {/each}
    </div>
  </section>
{/if}

<section class="section">
  <div class="section-head">
    <h2 class="section-title">Por pelada</h2>
    <div class="seg" role="tablist" aria-label="Filtro">
      {#each [['all', 'Todas'], ['open', 'Próximas'], ['past', 'Anteriores']] as [key, label] (key)}
        <button
          type="button"
          role="tab"
          aria-selected={filter === key}
          class:active={filter === key}
          onclick={() => (filter = key as typeof filter)}>{label}</button
        >
      {/each}
    </div>
  </div>

  {#if loading}
    <div class="skeleton" style="height: 220px;"></div>
  {:else if rows.length === 0}
    <div class="empty card">
      <Icon name="wallet" size={26} strokeWidth={1.5} />
      <p>Nenhuma pelada paga {filter === 'open' ? 'marcada' : filter === 'past' ? 'no histórico' : 'ainda'}.</p>
    </div>
  {:else}
    <ul class="table card">
      {#each rows as g, i (g.id)}
        {@const ratio = g.confirmed_count ? g.paid_count / g.confirmed_count : 0}
        <li in:rise={{ delay: stagger(i, 40) }}>
          <a href="/games/{g.id}" class="trow" onclick={(e) => go(e, `/games/${g.id}`)}>
            <span class="t-main">
              <span class="t-name">{g.name}</span>
              <span class="t-sub">{formatDayLabel(g.starts_at)} · {formatCurrency(g.price_cents)} por pessoa</span>
            </span>
            <span class="t-bar">
              <span class="bar"><span class="bar-fill" class:done={ratio === 1} style="--w: {ratio};"></span></span>
              <span class="t-count">{g.paid_count}/{g.confirmed_count} pagos</span>
            </span>
            <span class="t-money">
              <span class="t-received">{brl(g.paid_count * g.price_cents)}</span>
              <span class="t-expected">de {brl(g.confirmed_count * g.price_cents)}</span>
            </span>
            <span class="t-go"><Icon name="chevronRight" size={18} /></span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<p class="note"><Icon name="shield" size={15} /> Nesta versão os pagamentos são simulados: o jogador marca como pago pelo link da pelada.</p>

<style>
  .summary {
    display: grid;
    gap: 0.75rem;
  }

  @media (min-width: 720px) {
    .summary {
      grid-template-columns: 1.6fr 1fr;
    }
  }

  .big {
    position: relative;
    overflow: hidden;
    isolation: isolate;
    padding: 1.6rem;
    border-radius: var(--r-hero);
    color: #fff;
    background: linear-gradient(160deg, var(--night-2), var(--night));
    box-shadow: 0 30px 60px -30px rgba(10, 21, 48, 0.7);
  }

  .big-glow {
    position: absolute;
    z-index: -1;
    left: -60px;
    bottom: -160px;
    width: 360px;
    height: 360px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(18, 183, 106, 0.45), transparent 65%);
    animation: breathe 6s ease-in-out infinite alternate;
  }

  @keyframes breathe {
    to {
      transform: translate(80px, -20px) scale(1.2);
      opacity: 0.7;
    }
  }

  .big-label {
    margin: 0;
    font-size: 0.85rem;
    color: rgba(255, 255, 255, 0.65);
  }

  .big-value {
    margin: 0.2rem 0 1.1rem;
    font-family: var(--font-display);
    font-size: clamp(2.2rem, 8vw, 3.2rem);
    font-weight: 750;
    letter-spacing: -0.04em;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }

  .meter {
    height: 8px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    overflow: hidden;
  }

  .meter-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--go), var(--glow));
    transform-origin: left;
    box-shadow: 0 0 16px rgba(124, 231, 181, 0.6);
  }

  .big-foot {
    margin: 0.75rem 0 0;
    font-size: 0.9rem;
    color: rgba(255, 255, 255, 0.85);
  }

  .muted {
    color: rgba(255, 255, 255, 0.5);
  }

  .side {
    display: grid;
    gap: 0.75rem;
  }

  .mini {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    padding: 1.1rem 1.2rem;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--sh-1);
  }

  .mini-icon {
    display: inline-grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
  }

  .mini-icon.wait {
    background: var(--wait-soft);
    color: var(--wait-ink);
  }

  .mini-icon.go {
    background: var(--go-soft);
    color: var(--go-ink);
  }

  .mini-text {
    display: flex;
    flex-direction: column;
  }

  .mini-label {
    font-size: 0.85rem;
    color: var(--ink-3);
  }

  .mini-value {
    font-family: var(--font-display);
    font-size: 1.45rem;
    font-weight: 700;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
  }

  .section {
    margin-top: 2rem;
  }

  .owing {
    display: grid;
    gap: 0.75rem;
  }

  @media (min-width: 720px) {
    .owing {
      grid-template-columns: 1fr 1fr;
    }
  }

  .owe {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    text-decoration: none;
    color: inherit;
    border-left: 3px solid var(--wait);
    transition:
      transform 0.25s var(--ease-out),
      box-shadow 0.25s ease;
  }

  .owe:hover {
    transform: translateY(-2px);
    box-shadow: var(--sh-2);
  }

  .owe-head {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
  }

  .owe-name {
    font-weight: 600;
  }

  .owe-amount {
    font-weight: 650;
    color: var(--wait-ink);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .owe-when {
    font-size: 0.85rem;
    color: var(--ink-3);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    margin-top: 0.6rem;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.15rem 0.6rem 0.15rem 0.15rem;
    border-radius: 999px;
    background: var(--surface-2);
    font-size: 0.82rem;
    font-weight: 500;
  }

  .chip-more {
    padding: 0.2rem 0.6rem;
    color: var(--ink-3);
  }

  .seg {
    display: inline-flex;
    padding: 3px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--line);
  }

  .seg button {
    font: inherit;
    font-size: 0.82rem;
    font-weight: 550;
    padding: 0.35rem 0.75rem;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--ink-3);
    cursor: pointer;
    transition:
      background-color 0.2s ease,
      color 0.2s ease,
      box-shadow 0.2s ease;
  }

  .seg button.active {
    background: var(--surface);
    color: var(--ink);
    box-shadow: var(--sh-1);
  }

  .table {
    list-style: none;
    margin: 0;
    padding: 0.35rem;
  }

  .table li + li {
    border-top: 1px solid var(--line);
  }

  .trow {
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-areas:
      'main money'
      'bar bar';
    gap: 0.6rem 1rem;
    align-items: center;
    padding: 0.9rem 0.85rem;
    border-radius: var(--r-row);
    text-decoration: none;
    color: inherit;
    transition: background-color 0.15s ease;
  }

  .trow:hover {
    background: var(--surface-2);
  }

  .t-main {
    grid-area: main;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .t-name {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .t-sub {
    font-size: 0.84rem;
    color: var(--ink-3);
  }

  .t-bar {
    grid-area: bar;
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .bar {
    flex: 1;
    height: 6px;
    border-radius: 999px;
    background: var(--surface-2);
    box-shadow: inset 0 0 0 1px var(--line);
    overflow: hidden;
  }

  .bar-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--wait), #fdb022);
    transform-origin: left;
    transform: scaleX(var(--w));
    animation: grow 0.9s var(--ease-out) both;
  }

  .bar-fill.done {
    background: linear-gradient(90deg, var(--go), var(--glow));
  }

  @keyframes grow {
    from {
      transform: scaleX(0);
    }
  }

  .t-count {
    font-size: 0.8rem;
    color: var(--ink-3);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .t-money {
    grid-area: money;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  .t-received {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .t-expected {
    font-size: 0.8rem;
    color: var(--ink-3);
    white-space: nowrap;
  }

  .t-go {
    display: none;
    color: var(--ink-3);
    transition: transform 0.25s var(--ease-spring);
  }

  .trow:hover .t-go {
    transform: translateX(3px);
    color: var(--ink);
  }

  @media (min-width: 720px) {
    .trow {
      grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr) auto auto;
      grid-template-areas: 'main bar money go';
    }

    .t-go {
      grid-area: go;
      display: inline-flex;
    }
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    padding: 2.5rem 1rem;
    color: var(--ink-3);
    text-align: center;
  }

  .empty p {
    margin: 0;
  }

  .note {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 2rem 0 0;
    font-size: 0.85rem;
    color: var(--ink-3);
  }

  .error {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.8rem 1rem;
    border-radius: var(--r-ctl);
    background: var(--stop-soft);
    color: var(--stop-ink);
    font-weight: 500;
  }
</style>
