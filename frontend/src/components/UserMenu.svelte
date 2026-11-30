<script lang="ts">
  import { auth } from '../lib/auth.svelte';
  import { router } from '../lib/router.svelte';
  import { pop } from '../lib/motion';
  import Avatar from './Avatar.svelte';
  import Icon, { type IconName } from './Icon.svelte';

  let { onlogout }: { onlogout: () => void } = $props();

  let open = $state(false);
  let root = $state<HTMLDivElement>();

  const user = $derived(auth.user);
  const firstName = $derived(user?.name.trim().split(/\s+/)[0] ?? '');

  const items: { href: string; label: string; icon: IconName; hint?: string }[] = [
    { href: '/dashboard', label: 'Minhas peladas', icon: 'ball' },
    { href: '/financeiro', label: 'Financeiro', icon: 'trend' },
    { href: '/perfil', label: 'Perfil e preferências', icon: 'user' },
    { href: '/ajuda', label: 'Central de ajuda', icon: 'help' },
  ];

  function go(e: MouseEvent, to: string) {
    open = false;
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }

  function onWindowPointer(e: PointerEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) {
      open = false;
      root?.querySelector<HTMLButtonElement>('.trigger')?.focus();
    }
  }
</script>

<svelte:window onpointerdown={onWindowPointer} onkeydown={onKey} />

{#if user}
  <div class="menu" bind:this={root}>
    <button
      type="button"
      class="trigger"
      class:open
      aria-haspopup="menu"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      <Avatar name={user.name} size={30} />
      <span class="name">{firstName}</span>
      <span class="chev"><Icon name="chevronDown" size={15} strokeWidth={2} /></span>
    </button>

    {#if open}
      <div class="panel" role="menu" transition:pop={{ start: 0.96, duration: 180 }}>
        <a href="/perfil" class="who" role="menuitem" onclick={(e) => go(e, '/perfil')}>
          <Avatar name={user.name} size={40} />
          <span class="who-text">
            <span class="who-name">{user.name}</span>
            <span class="who-mail">{user.email}</span>
          </span>
        </a>
        <div class="sep"></div>
        {#each items as item (item.href)}
          <a
            href={item.href}
            class="item"
            class:current={router.pathname === item.href}
            role="menuitem"
            onclick={(e) => go(e, item.href)}
          >
            <Icon name={item.icon} size={17} />
            {item.label}
          </a>
        {/each}
        <div class="sep"></div>
        <button
          type="button"
          class="item item-danger"
          role="menuitem"
          onclick={() => {
            open = false;
            onlogout();
          }}
        >
          <Icon name="logout" size={17} />
          Sair
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .menu {
    position: relative;
  }

  .trigger {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0.2rem 0.5rem 0.2rem 0.2rem;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    font: inherit;
    color: inherit;
    cursor: pointer;
    transition:
      border-color 0.2s ease,
      box-shadow 0.2s ease,
      transform 0.2s var(--ease-out);
  }

  .trigger:hover,
  .trigger.open {
    border-color: var(--line-2);
    box-shadow: var(--sh-2);
  }

  .trigger:active {
    transform: scale(0.97);
  }

  .name {
    font-weight: 550;
    font-size: 0.9rem;
  }

  .chev {
    display: inline-flex;
    color: var(--ink-3);
    transition: transform 0.3s var(--ease-spring);
  }

  .open .chev {
    transform: rotate(180deg);
  }

  .panel {
    position: absolute;
    right: 0;
    top: calc(100% + 0.5rem);
    width: min(290px, calc(100vw - 2rem));
    padding: 0.4rem;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 18px;
    box-shadow: var(--sh-3);
    transform-origin: top right;
    z-index: 60;
  }

  .who {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.6rem;
    border-radius: 12px;
    text-decoration: none;
    color: inherit;
  }

  .who:hover {
    background: var(--surface-2);
  }

  .who-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .who-name {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .who-mail {
    font-size: 0.82rem;
    color: var(--ink-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sep {
    height: 1px;
    background: var(--line);
    margin: 0.35rem 0.4rem;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    width: 100%;
    padding: 0.62rem 0.7rem;
    border-radius: 10px;
    border: 0;
    background: none;
    font: inherit;
    font-size: 0.93rem;
    font-weight: 500;
    color: var(--ink-2);
    text-decoration: none;
    cursor: pointer;
    text-align: left;
    transition:
      background-color 0.15s ease,
      color 0.15s ease;
  }

  .item :global(svg) {
    color: var(--ink-3);
    transition: transform 0.25s var(--ease-spring);
  }

  .item:hover {
    background: var(--surface-2);
    color: var(--ink);
  }

  .item:hover :global(svg) {
    transform: translateX(2px);
    color: var(--ink);
  }

  .item.current {
    color: var(--ink);
    background: var(--surface-2);
  }

  .item-danger:hover {
    background: var(--stop-soft);
    color: var(--stop-ink);
  }

  .item-danger:hover :global(svg) {
    color: var(--stop-ink);
  }

  @media (max-width: 420px) {
    .name {
      display: none;
    }
  }
</style>
