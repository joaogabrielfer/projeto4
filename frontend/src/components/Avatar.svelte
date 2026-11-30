<script lang="ts">
  import { avatarColors, initials } from '../lib/avatar';

  let { name, size = 36, ring = false }: { name: string; size?: number; ring?: boolean } = $props();
  const colors = $derived(avatarColors(name));
</script>

<span
  class="avatar"
  class:avatar-ring={ring}
  style="--s: {size}px; --bg: {colors.bg}; --fg: {colors.fg};"
  aria-hidden="true">{initials(name)}</span
>

<style>
  .avatar {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: var(--s);
    height: var(--s);
    border-radius: 50%;
    background: var(--bg);
    color: var(--fg);
    font-size: calc(var(--s) * 0.38);
    font-weight: 650;
    letter-spacing: -0.01em;
    line-height: 1;
    user-select: none;
  }

  .avatar-ring {
    box-shadow: 0 0 0 2px var(--ring, #fff);
  }
</style>
