<script lang="ts">
  import { formatDateTime } from '../lib/format';
  import { rise, stagger } from '../lib/motion';
  import type { PaymentStatus } from '../lib/types';
  import Avatar from './Avatar.svelte';
  import Icon from './Icon.svelte';

  interface RosterPlayer {
    id: string;
    guest_name: string;
    payment_status: PaymentStatus;
    joined_at: string;
  }

  let {
    players,
    capacity,
    meId = null,
    showJoined = false,
    showPayment = true,
  }: {
    players: RosterPlayer[];
    capacity: number;
    meId?: string | null;
    showJoined?: boolean;
    showPayment?: boolean;
  } = $props();

  const MAX_EMPTY = 4;
  const open = $derived(Math.max(capacity - players.length, 0));
  const emptyShown = $derived(Math.min(open, MAX_EMPTY));
</script>

<ol class="roster">
  {#each players as p, idx (p.id)}
    <li class="row" class:me={p.id === meId} in:rise={{ delay: stagger(idx) }}>
      <span class="num">{idx + 1}</span>
      <Avatar name={p.guest_name} size={36} />
      <div class="who">
        <span class="name">
          {p.guest_name}
          {#if p.id === meId}<span class="you">Você</span>{/if}
        </span>
        {#if showJoined}
          <span class="sub">Entrou {formatDateTime(p.joined_at)}</span>
        {/if}
      </div>
      {#if showPayment}
        {#if p.payment_status === 'paid'}
          <span class="pill pill-paid">Pago</span>
        {:else}
          <span class="pill pill-pending">Pendente</span>
        {/if}
      {/if}
    </li>
  {/each}

  {#each { length: emptyShown } as _, i (i)}
    <li class="row empty" in:rise={{ delay: stagger(players.length + i) }}>
      <span class="num">{players.length + i + 1}</span>
      <span class="ghost"><Icon name="plus" size={16} strokeWidth={2} /></span>
      <span class="name">Vaga livre</span>
    </li>
  {/each}

  {#if open > emptyShown}
    <li class="row empty more">
      <span class="name">E mais {open - emptyShown} vagas livres</span>
    </li>
  {/if}
</ol>

<style>
  .roster {
    list-style: none;
    margin: 0;
    padding: 0.35rem;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--sh-1);
    display: grid;
    gap: 2px;
  }

  @media (min-width: 720px) {
    .roster {
      grid-template-columns: 1fr 1fr;
      column-gap: 0.35rem;
    }
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    min-height: 58px;
    padding: 0.5rem 0.75rem 0.5rem 0.5rem;
    border-radius: var(--r-row);
    transition: background-color 0.2s ease;
  }

  .row:not(.empty):hover {
    background: var(--surface-2);
  }

  .num {
    flex: none;
    width: 1.6rem;
    text-align: center;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ink-3);
  }

  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    font-weight: 550;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sub {
    font-size: 0.78rem;
    color: var(--ink-3);
  }

  .you {
    flex: none;
    height: 1.25rem;
    padding: 0 0.45rem;
    display: inline-grid;
    place-items: center;
    border-radius: 999px;
    background: var(--ink);
    color: #fff;
    font-size: 0.7rem;
    font-weight: 600;
  }

  .me {
    background: linear-gradient(90deg, var(--go-soft), rgba(232, 248, 239, 0.3));
    box-shadow: inset 0 0 0 1px rgba(18, 183, 106, 0.35);
    animation: me-glow 1.2s var(--ease-out);
  }

  .me:hover {
    background: linear-gradient(90deg, var(--go-soft), rgba(232, 248, 239, 0.5)) !important;
  }

  @keyframes me-glow {
    from {
      box-shadow:
        inset 0 0 0 1px rgba(18, 183, 106, 0.6),
        0 0 0 6px rgba(18, 183, 106, 0.18);
    }
  }

  .empty {
    color: var(--ink-3);
  }

  .ghost {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    border: 1.5px dashed var(--line-2);
    color: var(--ink-3);
  }

  .empty .name {
    font-weight: 450;
  }

  .more {
    justify-content: center;
    min-height: 44px;
    font-size: 0.875rem;
  }

  @media (min-width: 720px) {
    .more {
      grid-column: 1 / -1;
    }
  }
</style>
