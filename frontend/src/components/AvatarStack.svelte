<script lang="ts">
  import Avatar from './Avatar.svelte';

  let {
    names,
    max = 5,
    size = 32,
    ringColor = '#fff',
  }: { names: string[]; max?: number; size?: number; ringColor?: string } = $props();

  const shown = $derived(names.slice(0, max));
  const extra = $derived(Math.max(names.length - max, 0));
</script>

{#if names.length > 0}
  <span class="avstack" style="--ring: {ringColor}; --s: {size}px;">
    {#each shown as n, i (i + n)}
      <span class="item" style="--i: {i}"><Avatar name={n} {size} ring /></span>
    {/each}
    {#if extra > 0}
      <span class="item more" style="--i: {shown.length}">+{extra}</span>
    {/if}
  </span>
{/if}

<style>
  .avstack {
    display: inline-flex;
    align-items: center;
  }

  .item {
    display: inline-flex;
    margin-left: calc(var(--s) * -0.22);
    animation: stack-in 0.5s var(--ease-spring) backwards;
    animation-delay: calc(200ms + var(--i) * 60ms);
  }

  .item:first-child {
    margin-left: 0;
  }

  .more {
    display: inline-grid;
    place-items: center;
    min-width: var(--s);
    height: var(--s);
    padding: 0 0.35rem;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font-size: calc(var(--s) * 0.36);
    font-weight: 650;
    box-shadow: 0 0 0 2px var(--ring);
    backdrop-filter: blur(6px);
  }

  @keyframes stack-in {
    from {
      opacity: 0;
      transform: translateX(-6px) scale(0.6);
    }
  }
</style>
