<script lang="ts">
  import { formatDateTime } from '../lib/format';
  import { rise, stagger } from '../lib/motion';
  import Avatar from './Avatar.svelte';

  let {
    players,
    meId = null,
    showJoined = false,
    emptyText,
  }: {
    players: { id: string; guest_name: string; joined_at: string }[];
    meId?: string | null;
    showJoined?: boolean;
    emptyText: string;
  } = $props();
</script>

{#if players.length === 0}
  <p class="empty">{emptyText}</p>
{:else}
  <ol class="queue">
    {#each players as p, idx (p.id)}
      <li class="row" class:me={p.id === meId} in:rise={{ delay: stagger(idx) }}>
        <span class="pos">{idx + 1}º</span>
        <Avatar name={p.guest_name} size={32} />
        <span class="name">
          {p.guest_name}
          {#if p.id === meId}<span class="you">Você</span>{/if}
        </span>
        {#if showJoined}
          <span class="when">{formatDateTime(p.joined_at)}</span>
        {/if}
      </li>
    {/each}
  </ol>
{/if}

<style>
  .empty {
    padding: 1.25rem;
    border-radius: var(--r-card);
    border: 1.5px dashed var(--line-2);
    color: var(--ink-3);
    text-align: center;
    font-size: 0.925rem;
  }

  .queue {
    list-style: none;
    margin: 0;
    padding: 0.35rem;
    border-radius: var(--r-card);
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    display: grid;
    gap: 2px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    min-height: 52px;
    padding: 0.45rem 0.75rem 0.45rem 0.5rem;
    border-radius: var(--r-row);
  }

  .me {
    background: var(--wait-soft);
    box-shadow: inset 0 0 0 1px rgba(247, 144, 9, 0.35);
  }

  .pos {
    flex: none;
    display: grid;
    place-items: center;
    width: 1.9rem;
    height: 1.6rem;
    border-radius: 8px;
    background: var(--wait-soft);
    color: var(--wait-ink);
    font-size: 0.78rem;
    font-weight: 650;
  }

  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 0.45rem;
    font-weight: 550;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when {
    flex: none;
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
</style>
