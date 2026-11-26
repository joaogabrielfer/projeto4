<script lang="ts">
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { toDatetimeLocalValue } from '../lib/format';
  import { router } from '../lib/router.svelte';

  let { gameId = null }: { gameId?: string | null } = $props();

  let loading = $state(false);
  let submitting = $state(false);
  let error = $state<string | null>(null);

  let name = $state('');
  let description = $state('');
  let sport = $state('Futebol');
  let format = $state('7x7 Society');
  let startsAtLocal = $state('');
  let locationName = $state('');
  let locationAddress = $state('');
  let maxPlayers = $state(14);
  let priceReais = $state('25.00');

  const isEdit = $derived(Boolean(gameId));

  $effect(() => {
    const id = gameId;
    const token = auth.token;
    if (id && token) {
      loadExisting(token, id);
    } else if (!id) {
      // Default to tomorrow at 20:00 local time
      const tomorrow = new Date(Date.now() + 24 * 60 * 60 * 1000);
      tomorrow.setHours(20, 0, 0, 0);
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
      priceReais = (g.price_cents / 100).toFixed(2);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível carregar a pelada.';
    } finally {
      loading = false;
    }
  }

  function parsePriceCents(raw: string): number | null {
    const normalized = raw.trim().replace(',', '.');
    if (normalized === '') return 0;
    const value = Number(normalized);
    if (!Number.isFinite(value) || value < 0) return null;
    return Math.round(value * 100);
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    const token = auth.token;
    if (!token) return;

    error = null;

    const parsedDate = new Date(startsAtLocal);
    if (Number.isNaN(parsedDate.getTime())) {
      error = 'Informe uma data e horário válidos.';
      return;
    }

    const priceCents = parsePriceCents(priceReais);
    if (priceCents === null) {
      error = 'Informe um valor válido (ex: 25,00 ou 0).';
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
        router.navigate(`/games/${gameId}`, true);
      } else {
        const created = await api.createGame(token, payload);
        router.navigate(`/games/${created.id}`, true);
      }
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Erro ao salvar pelada.';
    } finally {
      submitting = false;
    }
  }
</script>

<div class="row-between" style="margin-bottom: 1rem;">
  <h1>{isEdit ? 'Editar pelada' : 'Nova pelada'}</h1>
  <button
    type="button"
    class="btn btn-secondary btn-sm"
    onclick={() => router.navigate(gameId ? `/games/${gameId}` : '/dashboard')}
  >
    Voltar
  </button>
</div>

{#if error}
  <div class="alert alert-error">{error}</div>
{/if}

{#if loading}
  <div class="card"><p class="muted" style="margin: 0;">Carregando dados...</p></div>
{:else}
  <form class="card stack" onsubmit={handleSubmit}>
    <div class="field">
      <label for="game-name">Nome da pelada *</label>
      <input
        id="game-name"
        type="text"
        bind:value={name}
        placeholder="Ex: Pelada de Quinta"
        required
        maxlength="120"
      />
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="sport">Esporte *</label>
        <input
          id="sport"
          type="text"
          bind:value={sport}
          placeholder="Ex: Futebol, Vôlei, Basquete"
          required
          maxlength="60"
        />
      </div>
      <div class="field">
        <label for="format">Formato / modalidade *</label>
        <input
          id="format"
          type="text"
          bind:value={format}
          placeholder="Ex: 7x7 Society, Futsal 5x5"
          required
          maxlength="60"
        />
      </div>
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="starts-at">Data e horário *</label>
        <input id="starts-at" type="datetime-local" bind:value={startsAtLocal} required />
      </div>
      <div class="field">
        <label for="max-players">Quantidade de vagas *</label>
        <input
          id="max-players"
          type="number"
          min="1"
          step="1"
          bind:value={maxPlayers}
          required
        />
      </div>
    </div>

    <div class="grid-2">
      <div class="field">
        <label for="location-name">Nome do local *</label>
        <input
          id="location-name"
          type="text"
          bind:value={locationName}
          placeholder="Ex: Arena Boa Viagem"
          required
          maxlength="120"
        />
      </div>
      <div class="field">
        <label for="price">Valor por participante (R$) *</label>
        <input
          id="price"
          type="text"
          inputmode="decimal"
          bind:value={priceReais}
          placeholder="25.00"
          required
        />
      </div>
    </div>

    <div class="field">
      <label for="location-address">Endereço (opcional)</label>
      <input
        id="location-address"
        type="text"
        bind:value={locationAddress}
        placeholder="Rua, número, bairro ou link do mapa"
        maxlength="250"
      />
    </div>

    <div class="field">
      <label for="description">Observações / descrição (opcional)</label>
      <textarea
        id="description"
        bind:value={description}
        placeholder="Ex: Chuteira society, colete incluso, chegar 15 min antes"
        maxlength="1000"
      ></textarea>
    </div>

    {#if isEdit}
      <p class="muted small" style="margin: 0;">
        Aumentar o número de vagas promove automaticamente os primeiros da lista de espera. Não é possível reduzir vagas abaixo dos confirmados atuais.
      </p>
    {/if}

    <div class="row">
      <button type="submit" class="btn btn-primary" disabled={submitting}>
        {submitting ? 'Salvando...' : isEdit ? 'Salvar alterações' : 'Criar pelada'}
      </button>
      <button
        type="button"
        class="btn btn-secondary"
        onclick={() => router.navigate(gameId ? `/games/${gameId}` : '/dashboard')}
      >
        Cancelar
      </button>
    </div>
  </form>
{/if}
