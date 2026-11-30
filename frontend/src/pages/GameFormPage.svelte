<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { formatCurrency, toDatetimeLocalValue } from '../lib/format';
  import { prefs } from '../lib/prefs.svelte';
  import { rise } from '../lib/motion';
  import { router } from '../lib/router.svelte';
  import { toasts } from '../lib/toast.svelte';

  let { gameId = null }: { gameId?: string | null } = $props();

  let loading = $state(false);
  let submitting = $state(false);
  let error = $state<string | null>(null);

  let name = $state('');
  let description = $state('');
  // New games start from the organizer's saved defaults (Perfil → Preferências).
  const defaults = prefs.value;
  let sport = $state(defaults.defaultSport);
  let format = $state(defaults.defaultFormat);
  let startsAtLocal = $state('');
  let locationName = $state('');
  let locationAddress = $state('');
  let maxPlayers = $state(defaults.defaultMaxPlayers);
  let priceReais = $state((defaults.defaultPriceCents / 100).toFixed(2).replace('.', ','));
  let minPlayers = $state(1);

  const isEdit = $derived(Boolean(gameId));
  const backTo = $derived(gameId ? `/games/${gameId}` : '/dashboard');

  const priceCentsPreview = $derived(parsePriceCents(priceReais));
  const totalPreview = $derived(
    priceCentsPreview && maxPlayers > 0 ? formatCurrency(priceCentsPreview * maxPlayers) : null,
  );

  const SPORTS = ['Futebol', 'Futsal', 'Society', 'Vôlei', 'Futevôlei', 'Basquete', 'Beach tennis', 'Handebol'];
  const FORMATS = ['5x5', '6x6', '7x7 Society', '8x8', '11x11', 'Futsal 5x5', 'Duplas', '4x4 areia'];

  $effect(() => {
    const id = gameId;
    const token = auth.token;
    if (id && token) {
      loadExisting(token, id);
    } else if (!id) {
      const tomorrow = new Date(Date.now() + 24 * 60 * 60 * 1000);
      tomorrow.setHours(defaults.defaultHour, 0, 0, 0);
      startsAtLocal = toDatetimeLocalValue(tomorrow.toISOString());
    }
  });

  async function loadExisting(token: string, id: string) {
    loading = true;
    error = null;
    try {
      const data = await api.listGameParticipants(token, id);
      const g = data.game;
      name = g.name;
      description = g.description ?? '';
      sport = g.sport;
      format = g.format;
      startsAtLocal = toDatetimeLocalValue(g.starts_at);
      locationName = g.location_name;
      locationAddress = g.location_address ?? '';
      maxPlayers = g.max_players;
      minPlayers = Math.max(1, g.confirmed_count);
      priceReais = (g.price_cents / 100).toFixed(2).replace('.', ',');
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível carregar a pelada.';
    } finally {
      loading = false;
    }
  }

  function parsePriceCents(raw: string): number | null {
    const normalized = raw.trim().replace(/\./g, '').replace(',', '.');
    if (normalized === '') return 0;
    const value = Number(normalized);
    if (!Number.isFinite(value) || value < 0) return null;
    return Math.round(value * 100);
  }

  function step(delta: number) {
    const next = Number(maxPlayers || 0) + delta;
    maxPlayers = Math.max(minPlayers, Math.min(200, next));
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    const token = auth.token;
    if (!token) return;

    error = null;

    const parsedDate = new Date(startsAtLocal);
    if (Number.isNaN(parsedDate.getTime())) {
      error = 'Informe uma data e um horário válidos.';
      return;
    }

    const priceCents = parsePriceCents(priceReais);
    if (priceCents === null) {
      error = 'Informe um valor válido, como 25,00. Use 0 para pelada gratuita.';
      return;
    }

    const payload = {
      name: name.trim(),
      description: description.trim() || null,
      sport: sport.trim(),
      format: format.trim(),
      starts_at: parsedDate.toISOString(),
      location_name: locationName.trim(),
      location_address: locationAddress.trim() || null,
      max_players: Number(maxPlayers),
      price_cents: priceCents,
    };

    submitting = true;
    try {
      if (gameId) {
        await api.updateGame(token, gameId, payload);
        toasts.success('Alterações salvas.');
        router.navigate(`/games/${gameId}`, true);
      } else {
        const created = await api.createGame(token, payload);
        toasts.success('Pelada criada. Copie o link e mande no grupo.');
        router.navigate(`/games/${created.id}`, true);
      }
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível salvar a pelada.';
    } finally {
      submitting = false;
    }
  }

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<div class="toolbar">
  <a href={backTo} class="btn btn-ghost btn-sm back" onclick={(e) => go(e, backTo)}>
    <Icon name="back" size={18} strokeWidth={2} />
    {isEdit ? 'Voltar para a pelada' : 'Minhas peladas'}
  </a>
</div>

<div class="page-head">
  <div>
    <h1 class="page-title">{isEdit ? 'Editar pelada' : 'Nova pelada'}</h1>
    <p class="page-sub">
      {isEdit
        ? 'As mudanças aparecem na hora para quem tem o link.'
        : 'Depois de criar, você recebe o link para mandar no grupo.'}
    </p>
  </div>
</div>

{#if loading}
  <div class="skeleton" style="height: 560px;" aria-busy="true" aria-label="Carregando"></div>
{:else}
  <form class="form" onsubmit={handleSubmit}>
    <div class="group" role="group" aria-labelledby="grp-1">
      <h2 id="grp-1" class="group-title">Partida</h2>
      <div class="group-body">
        <div class="field">
          <label class="label" for="game-name">Nome da pelada</label>
          <input
            id="game-name"
            class="input"
            type="text"
            bind:value={name}
            placeholder="Pelada de quinta"
            required
            maxlength="120"
          />
        </div>
        <div class="grid-2">
          <div class="field">
            <label class="label" for="sport">Esporte</label>
            <input id="sport" class="input" type="text" list="sports" bind:value={sport} required maxlength="60" />
            <datalist id="sports">
              {#each SPORTS as s (s)}<option value={s}></option>{/each}
            </datalist>
          </div>
          <div class="field">
            <label class="label" for="format">Formato</label>
            <input id="format" class="input" type="text" list="formats" bind:value={format} required maxlength="60" />
            <datalist id="formats">
              {#each FORMATS as f (f)}<option value={f}></option>{/each}
            </datalist>
          </div>
        </div>
      </div>
    </div>

    <div class="group" role="group" aria-labelledby="grp-2">
      <h2 id="grp-2" class="group-title">Quando e onde</h2>
      <div class="group-body">
        <div class="field">
          <label class="label" for="starts-at">Data e horário</label>
          <input id="starts-at" class="input" type="datetime-local" bind:value={startsAtLocal} required />
        </div>
        <div class="field">
          <label class="label" for="location-name">Local</label>
          <input
            id="location-name"
            class="input"
            type="text"
            bind:value={locationName}
            placeholder="Arena Boa Viagem"
            required
            maxlength="120"
          />
        </div>
        <div class="field">
          <label class="label" for="location-address">
            Endereço <span class="label-optional">(opcional)</span>
          </label>
          <input
            id="location-address"
            class="input"
            type="text"
            bind:value={locationAddress}
            placeholder="Rua, número e bairro, ou link do mapa"
            maxlength="250"
          />
        </div>
      </div>
    </div>

    <div class="group" role="group" aria-labelledby="grp-3">
      <h2 id="grp-3" class="group-title">Vagas e valor</h2>
      <div class="group-body">
        <div class="grid-2">
          <div class="field">
            <label class="label" for="max-players">Vagas</label>
            <div class="stepper">
              <button
                type="button"
                class="step-btn"
                aria-label="Diminuir vagas"
                onclick={() => step(-1)}
                disabled={maxPlayers <= minPlayers}
              >
                <Icon name="minus" strokeWidth={2.25} />
              </button>
              <input
                id="max-players"
                class="input step-input"
                type="number"
                inputmode="numeric"
                min={minPlayers}
                max="200"
                step="1"
                bind:value={maxPlayers}
                required
              />
              <button type="button" class="step-btn" aria-label="Aumentar vagas" onclick={() => step(1)}>
                <Icon name="plus" strokeWidth={2.25} />
              </button>
            </div>
          </div>
          <div class="field">
            <label class="label" for="price">Valor por pessoa</label>
            <div class="affix">
              <span class="affix-label" aria-hidden="true">R$</span>
              <input
                id="price"
                class="input affix-input"
                type="text"
                inputmode="decimal"
                bind:value={priceReais}
                placeholder="0,00"
                required
              />
            </div>
          </div>
        </div>
        <p class="field-hint">
          {#if priceCentsPreview === 0}
            Pelada gratuita: a lista de pagamentos não aparece.
          {:else if totalPreview}
            Com todas as vagas preenchidas, você recebe {totalPreview}.
          {:else}
            Use vírgula para os centavos, como 25,00.
          {/if}
        </p>
        {#if isEdit}
          <p class="field-hint">
            Se você aumentar as vagas, os primeiros da lista de espera entram automaticamente. Não dá para ter menos vagas do que confirmados ({minPlayers}).
          </p>
        {/if}
      </div>
    </div>

    <div class="group" role="group" aria-labelledby="grp-4">
      <h2 id="grp-4" class="group-title">Recado</h2>
      <div class="group-body">
        <div class="field">
          <label class="label" for="description">
            Recado para os jogadores <span class="label-optional">(opcional)</span>
          </label>
          <textarea
            id="description"
            class="input"
            bind:value={description}
            placeholder="Chuteira society, colete incluso. Chegar 15 min antes."
            maxlength="1000"
          ></textarea>
        </div>
      </div>
    </div>

    {#if error}
      <p class="error" role="alert" in:rise={{ y: -4, duration: 250 }}><Icon name="alert" size={16} /> {error}</p>
    {/if}

    <div class="actions">
      <a href={backTo} class="btn btn-ghost" onclick={(e) => go(e, backTo)}>Descartar</a>
      <button type="submit" class="btn btn-primary btn-lg" disabled={submitting}>
        {#if submitting}<span class="spinner" aria-hidden="true"></span>{/if}
        {isEdit ? 'Salvar alterações' : 'Criar pelada'}
      </button>
    </div>
  </form>
{/if}

<style>
  .back {
    margin-left: -0.75rem;
  }

  .form {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-hero);
    box-shadow: var(--sh-2);
  }

  .group {
    margin: 0;
    padding: 1.4rem 1.25rem;
    border-top: 1px solid var(--line);
    min-width: 0;
  }

  .group:first-child {
    border-top: none;
  }

  @media (min-width: 680px) {
    .group {
      display: grid;
      grid-template-columns: 180px minmax(0, 1fr);
      gap: 2rem;
      padding: 1.75rem 1.75rem;
    }
  }

  .group-title {
    margin-bottom: 1rem;
    font-family: var(--font-display);
    font-size: 1.15rem;
    font-weight: 650;
    letter-spacing: -0.02em;
    line-height: 1.3;
  }

  @media (min-width: 680px) {
    .group-title {
      margin: 0;
    }
  }

  .group-body {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }

  .grid-2 {
    display: grid;
    gap: 1rem;
  }

  @media (min-width: 480px) {
    .grid-2 {
      grid-template-columns: 1fr 1fr;
    }
  }

  .stepper {
    display: flex;
    align-items: stretch;
    border: 1px solid var(--line-2);
    border-radius: var(--r-ctl);
    overflow: hidden;
  }

  .stepper:focus-within {
    border-color: var(--ink);
    box-shadow: 0 0 0 3px rgba(13, 20, 36, 0.08);
  }

  .step-btn {
    flex: none;
    width: 46px;
    border: none;
    background: var(--surface-2);
    color: var(--ink);
    display: grid;
    place-items: center;
    cursor: pointer;
  }

  .step-btn:hover:not(:disabled) {
    background: var(--line);
  }

  .step-btn:disabled {
    color: var(--ink-3);
    cursor: not-allowed;
  }

  .step-btn:focus-visible {
    box-shadow: inset 0 0 0 2px var(--ink);
  }

  .step-input {
    flex: 1;
    min-width: 0;
    border: none;
    border-radius: 0;
    text-align: center;
    font-family: var(--font-display);
    font-size: 1.35rem;
    font-weight: 600;
    -moz-appearance: textfield;
    appearance: textfield;
  }

  .step-input::-webkit-inner-spin-button,
  .step-input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .step-input:focus {
    box-shadow: none;
  }

  .affix {
    position: relative;
  }

  .affix-label {
    position: absolute;
    left: 0.85rem;
    top: 50%;
    transform: translateY(-50%);
    font-weight: 600;
    color: var(--ink-2);
    pointer-events: none;
  }

  .affix-input {
    padding-left: 2.6rem;
    font-family: var(--font-display);
    font-size: 1.35rem;
    font-weight: 600;
  }

  .error {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0 1.25rem 1rem;
    padding: 0.75rem 1rem;
    border-radius: var(--r-ctl);
    background: var(--stop-soft);
    color: var(--stop-ink);
  }

  .actions {
    position: sticky;
    bottom: 0;
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 0.5rem;
    padding: 1rem 1.25rem;
    border-top: 1px solid var(--line);
    background: rgba(255, 255, 255, 0.94);
    backdrop-filter: blur(8px);
    border-radius: 0 0 var(--r-hero) var(--r-hero);
  }

  @media (min-width: 680px) {
    .actions {
      padding: 1rem 1.75rem;
    }
  }
</style>
