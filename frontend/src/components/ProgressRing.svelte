<script lang="ts">
  import { cubicOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import { reducedMotion } from '../lib/motion';

  let {
    value,
    max,
    size = 120,
    stroke = 10,
    tone = 'light',
    label = true,
  }: {
    value: number;
    max: number;
    size?: number;
    stroke?: number;
    tone?: 'light' | 'dark';
    label?: boolean;
  } = $props();

  const progress = new Tween(0, { duration: 1100, easing: cubicOut });
  const count = new Tween(0, { duration: 1100, easing: cubicOut });

  $effect(() => {
    const ratio = max > 0 ? Math.min(value / max, 1) : 0;
    const instant = reducedMotion() ? { duration: 0 } : undefined;
    progress.set(ratio, instant);
    count.set(value, instant);
  });

  const r = $derived((size - stroke) / 2);
  const c = $derived(2 * Math.PI * r);
  const full = $derived(value >= max);
  const uid = Math.random().toString(36).slice(2, 8);
</script>

<div class="ring ring-{tone}" class:ring-full={full} style="--size: {size}px;">
  <svg width={size} height={size} viewBox="0 0 {size} {size}" aria-hidden="true">
    <defs>
      <linearGradient id="rg-{uid}" x1="0" y1="0" x2="1" y2="1">
        {#if full}
          <stop offset="0%" stop-color="#FDB022" />
          <stop offset="100%" stop-color="#F79009" />
        {:else}
          <stop offset="0%" stop-color="#7CE7B5" />
          <stop offset="100%" stop-color="#12B76A" />
        {/if}
      </linearGradient>
    </defs>
    <circle class="track" cx={size / 2} cy={size / 2} {r} stroke-width={stroke} />
    <circle
      class="bar"
      cx={size / 2}
      cy={size / 2}
      {r}
      stroke-width={stroke}
      stroke="url(#rg-{uid})"
      stroke-dasharray={c}
      stroke-dashoffset={c * (1 - progress.current)}
    />
  </svg>
  {#if label}
    <div class="center">
      <span class="num">{Math.round(count.current)}</span>
      <span class="of">de {max}</span>
    </div>
  {/if}
</div>

<style>
  .ring {
    position: relative;
    flex: none;
    width: var(--size);
    height: var(--size);
  }

  svg {
    transform: rotate(-90deg);
    overflow: visible;
  }

  circle {
    fill: none;
  }

  .track {
    stroke: rgba(13, 20, 36, 0.08);
  }

  .ring-dark .track {
    stroke: rgba(255, 255, 255, 0.1);
  }

  .bar {
    stroke-linecap: round;
  }

  .ring-dark .bar {
    filter: drop-shadow(0 0 6px rgba(124, 231, 181, 0.55));
  }

  .ring-dark.ring-full .bar {
    filter: drop-shadow(0 0 6px rgba(247, 144, 9, 0.55));
  }

  .center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    line-height: 1;
  }

  .num {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: calc(var(--size) * 0.3);
    letter-spacing: -0.04em;
  }

  .of {
    margin-top: 0.2rem;
    font-size: calc(var(--size) * 0.105);
    opacity: 0.65;
    font-weight: 500;
  }
</style>
