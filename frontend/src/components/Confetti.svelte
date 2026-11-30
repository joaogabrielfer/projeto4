<script lang="ts">
  import { untrack } from 'svelte';
  import { celebrate } from '../lib/celebrate.svelte';
  import { reducedMotion } from '../lib/motion';

  const COLORS = ['#12B76A', '#7CE7B5', '#F79009', '#FDB022', '#9CBCFF', '#0D1424', '#F04438'];

  interface Piece {
    id: number;
    x: number;
    y: number;
    r: number;
    color: string;
    w: number;
    h: number;
    delay: number;
  }

  let pieces = $state<Piece[]>([]);
  let seq = 0;

  $effect(() => {
    const n = celebrate.burst;
    if (n === 0 || reducedMotion()) return;
    const batch: Piece[] = Array.from({ length: 44 }, () => {
      const angle = Math.random() * Math.PI * 2;
      const dist = 120 + Math.random() * 220;
      return {
        id: ++seq,
        x: Math.cos(angle) * dist,
        y: Math.sin(angle) * dist * 0.7 - 80,
        r: Math.random() * 720 - 360,
        color: COLORS[Math.floor(Math.random() * COLORS.length)],
        w: 6 + Math.random() * 6,
        h: 8 + Math.random() * 10,
        delay: Math.random() * 80,
      };
    });
    // Read `pieces` untracked: this effect must depend on `burst` only,
    // otherwise writing `pieces` re-triggers it in an endless loop.
    untrack(() => {
      pieces = [...pieces, ...batch];
    });
    const ids = new Set(batch.map((p) => p.id));
    setTimeout(() => {
      pieces = pieces.filter((p) => !ids.has(p.id));
    }, 1600);
  });
</script>

<div class="confetti" aria-hidden="true">
  {#each pieces as p (p.id)}
    <span
      class="piece"
      style="--x: {p.x}px; --y: {p.y}px; --r: {p.r}deg; --c: {p.color}; --w: {p.w}px; --h: {p.h}px; --d: {p.delay}ms;"
    ></span>
  {/each}
</div>

<style>
  .confetti {
    position: fixed;
    z-index: 90;
    left: 50%;
    top: 42%;
    width: 0;
    height: 0;
    pointer-events: none;
  }

  .piece {
    position: absolute;
    width: var(--w);
    height: var(--h);
    border-radius: 2px;
    background: var(--c);
    opacity: 0;
    animation: burst 1.4s cubic-bezier(0.15, 0.7, 0.3, 1) var(--d) forwards;
  }

  @keyframes burst {
    0% {
      opacity: 1;
      transform: translate(0, 0) rotate(0) scale(0.4);
    }
    60% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: translate(var(--x), calc(var(--y) + 260px)) rotate(var(--r)) scale(1);
    }
  }
</style>
