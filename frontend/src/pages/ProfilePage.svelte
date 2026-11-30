<script lang="ts">
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';
  import Avatar from '../components/Avatar.svelte';
  import Icon, { type IconName } from '../components/Icon.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { confirmDialog } from '../lib/confirm.svelte';
  import { formatCurrency } from '../lib/format';
  import { reducedMotion, rise, stagger } from '../lib/motion';
  import { prefs, type Prefs } from '../lib/prefs.svelte';
  import { router } from '../lib/router.svelte';
  import { toasts } from '../lib/toast.svelte';
  import type { Game } from '../lib/types';

  let games = $state<Game[]>([]);
  let loading = $state(true);

  // Editable copy of the saved preferences; "Salvar" writes it back.
  let draft = $state<Prefs>({ ...prefs.value });
  let priceText = $state(centsToText(prefs.value.defaultPriceCents));
  const dirty = $derived(
    JSON.stringify({ ...draft, defaultPriceCents: textToCents(priceText) }) !== JSON.stringify(prefs.value),
  );

  const SPORTS = ['Futebol', 'Futsal', 'Society', 'Vôlei', 'Futevôlei', 'Basquete', 'Beach tennis'];
  const FORMATS = ['5x5', '6x6', '7x7 Society', '8x8', '11x11', 'Futsal 5x5', 'Duplas'];

  const user = $derived(auth.user);
  const memberSince = $derived(
    user
      ? new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric' }).format(new Date(user.created_at))
      : '',
  );

  const stats = $derived.by(() => {
    const played = games.filter((g) => g.status !== 'cancelled');
    const players = played.reduce((n, g) => n + g.confirmed_count, 0);
    const received = played.reduce((n, g) => n + g.paid_count * g.price_cents, 0);
    const paidGames = played.filter((g) => g.price_cents > 0);
    const due = paidGames.reduce((n, g) => n + g.confirmed_count, 0);
    const paid = paidGames.reduce((n, g) => n + g.paid_count, 0);
    return {
      games: played.length,
      players,
      received,
      rate: due ? Math.round((paid / due) * 100) : 0,
    };
  });

  const tGames = new Tween(0, { duration: 900, easing: cubicOut });
  const tPlayers = new Tween(0, { duration: 900, easing: cubicOut });
  const tReceived = new Tween(0, { duration: 1100, easing: cubicOut });
  const tRate = new Tween(0, { duration: 1000, easing: cubicOut });

  $effect(() => {
    const s = stats;
    const o = reducedMotion() ? { duration: 0 } : undefined;
    tGames.set(s.games, o);
    tPlayers.set(s.players, o);
    tReceived.set(s.received, o);
    tRate.set(s.rate, o);
  });

  $effect(() => {
    const token = auth.token;
    if (!token) return;
    api
      .listMyGames(token)
      .then((g) => (games = g))
      .catch((err) => toasts.error(err instanceof ApiError ? err.message : 'Não foi possível carregar suas estatísticas.'))
      .finally(() => (loading = false));
  });

  function centsToText(c: number) {
    return (c / 100).toFixed(2).replace('.', ',');
  }

  function textToCents(t: string) {
    const v = Number(t.trim().replace(/\./g, '').replace(',', '.'));
    return Number.isFinite(v) && v >= 0 ? Math.round(v * 100) : 0;
  }

  function save(e: SubmitEvent) {
    e.preventDefault();
    prefs.save({ ...draft, defaultPriceCents: textToCents(priceText) });
    priceText = centsToText(prefs.value.defaultPriceCents);
    toasts.success('Preferências salvas.');
  }

  function discard() {
    draft = { ...prefs.value };
    priceText = centsToText(prefs.value.defaultPriceCents);
  }

  async function logout() {
    const ok = await confirmDialog.ask({
      title: 'Sair da conta?',
      message: 'Suas peladas continuam salvas. É só entrar de novo com seu e-mail.',
      confirmLabel: 'Sair',
      cancelLabel: 'Ficar',
    });
    if (!ok) return;
    auth.logout();
    router.navigate('/login', true);
  }

  const toggles: { key: 'notifyFull' | 'notifyPayments' | 'dailySummary'; icon: IconName; title: string; body: string }[] = [
    { key: 'notifyFull', icon: 'users', title: 'Quando a pelada lotar', body: 'Aviso assim que a última vaga for preenchida.' },
    { key: 'notifyPayments', icon: 'wallet', title: 'Novos pagamentos', body: 'Cada vez que alguém marcar o pagamento como feito.' },
    { key: 'dailySummary', icon: 'bell', title: 'Resumo no dia do jogo', body: 'Lista final e quem falta pagar, às 9h.' },
  ];

  const statCards = $derived([
    { label: 'Peladas organizadas', value: Math.round(tGames.current).toString(), icon: 'ball' as IconName },
    { label: 'Presenças confirmadas', value: Math.round(tPlayers.current).toString(), icon: 'users' as IconName },
    { label: 'Total recebido', value: formatCurrency(Math.round(tReceived.current)).replace('Gratuito', 'R$ 0,00'), icon: 'wallet' as IconName },
    { label: 'Taxa de pagamento', value: `${Math.round(tRate.current)}%`, icon: 'trend' as IconName },
  ]);
</script>

<svelte:head>
  <title>Perfil · Pelada</title>
</svelte:head>

{#if user}
  <section class="id-card">
    <div class="id-glow" aria-hidden="true"></div>
    <div class="id-avatar"><Avatar name={user.name} size={76} /></div>
    <div class="id-text">
      <p class="eyebrow">Organizador</p>
      <h1 class="id-name">{user.name}</h1>
      <p class="id-meta">
        <span><Icon name="mail" size={15} /> {user.email}</span>
        <span><Icon name="calendar" size={15} /> Desde {memberSince}</span>
      </p>
    </div>
  </section>

  <ul class="stats" aria-label="Seus números">
    {#each statCards as s, i (s.label)}
      <li class="stat" in:rise={{ delay: stagger(i, 70) }}>
        <span class="stat-icon"><Icon name={s.icon} size={18} /></span>
        <span class="stat-value" class:skeleton-text={loading}>{s.value}</span>
        <span class="stat-label">{s.label}</span>
      </li>
    {/each}
  </ul>

  <form class="card prefs" onsubmit={save}>
    <div class="card-head">
      <div>
        <h2 class="card-title">Padrões para novas peladas</h2>
        <p class="card-sub">Já vêm preenchidos quando você cria uma pelada. Dá para mudar em cada uma.</p>
      </div>
    </div>

    <div class="grid">
      <label class="field">
        <span class="label">Esporte</span>
        <select class="input" bind:value={draft.defaultSport}>
          {#each SPORTS as s (s)}<option>{s}</option>{/each}
        </select>
      </label>
      <label class="field">
        <span class="label">Formato</span>
        <select class="input" bind:value={draft.defaultFormat}>
          {#each FORMATS as f (f)}<option>{f}</option>{/each}
        </select>
      </label>
      <label class="field">
        <span class="label">Vagas</span>
        <input class="input" type="number" min="2" max="100" bind:value={draft.defaultMaxPlayers} />
      </label>
      <label class="field">
        <span class="label">Valor por pessoa</span>
        <span class="money-input">
          <span class="prefix">R$</span>
          <input class="input" inputmode="decimal" bind:value={priceText} />
        </span>
      </label>
      <label class="field">
        <span class="label">Horário</span>
        <select class="input" bind:value={draft.defaultHour}>
          {#each Array.from({ length: 17 }, (_, i) => i + 7) as h (h)}
            <option value={h}>{String(h).padStart(2, '0')}:00</option>
          {/each}
        </select>
      </label>
    </div>

    <div class="divider"></div>

    <div class="card-head">
      <div>
        <h2 class="card-title">Notificações</h2>
        <p class="card-sub">Envio por e-mail chega em breve. Suas escolhas já ficam guardadas.</p>
      </div>
      <span class="soon">Em breve</span>
    </div>

    <ul class="toggles">
      {#each toggles as t (t.key)}
        <li>
          <label class="toggle-row">
            <span class="toggle-icon"><Icon name={t.icon} size={18} /></span>
            <span class="toggle-text">
              <span class="toggle-title">{t.title}</span>
              <span class="toggle-body">{t.body}</span>
            </span>
            <input type="checkbox" class="switch" bind:checked={draft[t.key]} />
          </label>
        </li>
      {/each}
    </ul>

    <div class="save-bar" class:show={dirty}>
      <span class="save-note">Alterações não salvas</span>
      <button type="button" class="btn btn-ghost btn-sm" onclick={discard}>Descartar</button>
      <button type="submit" class="btn btn-primary btn-sm">Salvar</button>
    </div>
  </form>

  <section class="card account">
    <h2 class="card-title">Conta</h2>
    <ul class="rows">
      <li class="row">
        <span class="row-label">Nome</span>
        <span class="row-value">{user.name}</span>
      </li>
      <li class="row">
        <span class="row-label">E-mail</span>
        <span class="row-value">{user.email}</span>
      </li>
      <li class="row">
        <span class="row-label">Senha</span>
        <span class="row-value">••••••••</span>
        <span class="soon">Troca em breve</span>
      </li>
    </ul>
    <div class="account-actions">
      <a href="/ajuda" class="btn btn-secondary" onclick={(e) => { e.preventDefault(); router.navigate('/ajuda'); }}>
        <Icon name="help" size={17} /> Central de ajuda
      </a>
      <button type="button" class="btn btn-danger-ghost" onclick={logout}>
        <Icon name="logout" size={17} /> Sair da conta
      </button>
    </div>
  </section>
{/if}

<style>
  .id-card {
    position: relative;
    overflow: hidden;
    isolation: isolate;
    display: flex;
    align-items: center;
    gap: 1.25rem;
    padding: 1.75rem;
    border-radius: var(--r-hero);
    color: #fff;
    background:
      radial-gradient(90% 120% at 0% 0%, #1b3170 0%, transparent 60%),
      linear-gradient(160deg, var(--night-2), var(--night));
    box-shadow: 0 30px 60px -30px rgba(10, 21, 48, 0.7);
  }

  .id-glow {
    position: absolute;
    z-index: -1;
    right: -80px;
    top: -120px;
    width: 320px;
    height: 320px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(124, 231, 181, 0.35), transparent 65%);
    animation: drift 9s ease-in-out infinite alternate;
  }

  @keyframes drift {
    to {
      transform: translate(-60px, 40px) scale(1.15);
    }
  }

  .id-avatar {
    flex: none;
    border-radius: 50%;
    padding: 4px;
    background: conic-gradient(from 200deg, var(--glow), #9cbcff, var(--glow));
    animation: spin-in 0.9s var(--ease-spring) both;
  }

  .id-avatar :global(.avatar) {
    box-shadow: 0 0 0 3px var(--night-2);
  }

  @keyframes spin-in {
    from {
      transform: rotate(-90deg) scale(0.6);
      opacity: 0;
    }
  }

  .eyebrow {
    margin: 0;
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--glow);
  }

  .id-name {
    margin: 0.15rem 0 0.4rem;
    font-family: var(--font-display);
    font-size: clamp(1.6rem, 5vw, 2.2rem);
    font-weight: 750;
    letter-spacing: -0.035em;
    line-height: 1.05;
  }

  .id-meta {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem 1.1rem;
    font-size: 0.9rem;
    color: rgba(255, 255, 255, 0.7);
  }

  .id-meta span {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .stats {
    list-style: none;
    padding: 0;
    margin: 1rem 0 1.5rem;
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.75rem;
  }

  @media (min-width: 720px) {
    .stats {
      grid-template-columns: repeat(4, 1fr);
    }
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding: 1rem 1.1rem;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--sh-1);
  }

  .stat-icon {
    display: inline-grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: var(--go-soft);
    color: var(--go-ink);
    margin-bottom: 0.5rem;
  }

  .stat-value {
    font-family: var(--font-display);
    font-size: 1.55rem;
    font-weight: 750;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .skeleton-text {
    color: transparent;
    background: var(--surface-2);
    border-radius: 8px;
    width: 60%;
  }

  .stat-label {
    font-size: 0.85rem;
    color: var(--ink-3);
  }

  .card + .card {
    margin-top: 1rem;
  }

  .card-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 1rem;
    margin-bottom: 1.1rem;
  }

  .card-title {
    margin: 0;
    font-family: var(--font-display);
    font-size: 1.2rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .card-sub {
    margin: 0.25rem 0 0;
    font-size: 0.9rem;
    color: var(--ink-3);
  }

  .grid {
    display: grid;
    gap: 0.9rem;
    grid-template-columns: 1fr 1fr;
  }

  @media (min-width: 720px) {
    .grid {
      grid-template-columns: 1.1fr 1.35fr 0.8fr 1fr 0.95fr;
    }
  }

  .grid .field {
    margin: 0;
    min-width: 0;
  }

  .money-input {
    position: relative;
    display: block;
  }

  .money-input .input {
    padding-left: 2.4rem;
  }

  .prefix {
    position: absolute;
    left: 0.9rem;
    top: 50%;
    transform: translateY(-50%);
    color: var(--ink-3);
    font-weight: 500;
    pointer-events: none;
  }

  .divider {
    height: 1px;
    background: var(--line);
    margin: 1.5rem 0;
  }

  .soon {
    flex: none;
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    padding: 0.25rem 0.55rem;
    border-radius: 999px;
    background: var(--surface-2);
    color: var(--ink-3);
    border: 1px solid var(--line);
  }

  .toggles {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.25rem;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 0.85rem;
    padding: 0.75rem 0.5rem;
    margin: 0 -0.5rem;
    border-radius: var(--r-row);
    cursor: pointer;
    transition: background-color 0.15s ease;
  }

  .toggle-row:hover {
    background: var(--surface-2);
  }

  .toggle-icon {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--ink-2);
  }

  .toggle-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .toggle-title {
    font-weight: 550;
  }

  .toggle-body {
    font-size: 0.86rem;
    color: var(--ink-3);
  }

  .switch {
    appearance: none;
    flex: none;
    position: relative;
    width: 46px;
    height: 28px;
    margin: 0;
    border-radius: 999px;
    background: var(--line-2);
    cursor: pointer;
    transition: background-color 0.25s ease;
  }

  .switch::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgba(13, 20, 36, 0.25);
    transition: transform 0.35s var(--ease-spring);
  }

  .switch:checked {
    background: var(--go);
  }

  .switch:checked::after {
    transform: translateX(18px);
  }

  .switch:focus-visible {
    outline: 2px solid var(--go);
    outline-offset: 2px;
  }

  .save-bar {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 1.25rem;
    padding-top: 1rem;
    border-top: 1px solid var(--line);
    opacity: 0.45;
    transition: opacity 0.25s ease;
  }

  .save-bar.show {
    opacity: 1;
  }

  .save-note {
    margin-right: auto;
    font-size: 0.85rem;
    color: var(--wait-ink);
    font-weight: 500;
    visibility: hidden;
  }

  .save-bar.show .save-note {
    visibility: visible;
    animation: nudge 0.5s var(--ease-spring);
  }

  @keyframes nudge {
    from {
      transform: translateX(-6px);
      opacity: 0;
    }
  }

  .rows {
    list-style: none;
    margin: 0.75rem 0 0;
    padding: 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.85rem 0;
    border-bottom: 1px solid var(--line);
  }

  .row-label {
    width: 72px;
    flex: none;
    font-size: 0.88rem;
    color: var(--ink-3);
  }

  .row-value {
    flex: 1;
    min-width: 0;
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  .account-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 1.25rem;
  }

  @media (max-width: 520px) {
    .id-card {
      flex-direction: column;
      align-items: flex-start;
      padding: 1.5rem;
    }
  }
</style>
