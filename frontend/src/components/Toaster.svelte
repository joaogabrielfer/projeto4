<script lang="ts">
  import { flip } from 'svelte/animate';
  import { pop } from '../lib/motion';
  import { toasts } from '../lib/toast.svelte';
  import Icon from './Icon.svelte';
</script>

<div class="toaster" aria-live="polite">
  {#each toasts.items as t (t.id)}
    <div class="toast toast-{t.tone}" role={t.tone === 'error' ? 'alert' : 'status'} in:pop={{ start: 0.9, duration: 320 }} out:pop={{ duration: 180 }} animate:flip={{ duration: 250 }}>
      <span class="icon">
        <Icon name={t.tone === 'error' ? 'alert' : t.tone === 'info' ? 'sparkle' : 'check'} size={16} strokeWidth={2.25} />
      </span>
      <span class="msg">{t.message}</span>
      <button type="button" class="close" aria-label="Fechar aviso" onclick={() => toasts.dismiss(t.id)}>
        <Icon name="x" size={14} strokeWidth={2} />
      </button>
    </div>
  {/each}
</div>

<style>
  .toaster {
    position: fixed;
    z-index: 100;
    left: 50%;
    bottom: max(1.25rem, env(safe-area-inset-bottom));
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    width: min(440px, calc(100vw - 2rem));
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 0.7rem;
    width: 100%;
    padding: 0.7rem 0.7rem 0.7rem 0.8rem;
    border-radius: 16px;
    background: rgba(13, 20, 36, 0.94);
    color: #fff;
    box-shadow:
      0 0 0 1px rgba(255, 255, 255, 0.06) inset,
      0 16px 40px -12px rgba(13, 20, 36, 0.5);
    backdrop-filter: blur(12px);
    font-size: 0.925rem;
    font-weight: 500;
  }

  .icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
  }

  .toast-success .icon {
    background: var(--go);
  }

  .toast-error .icon {
    background: var(--stop);
  }

  .toast-info .icon {
    background: #3b5bdb;
  }

  .msg {
    flex: 1;
    min-width: 0;
  }

  .close {
    flex: none;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: rgba(255, 255, 255, 0.55);
    cursor: pointer;
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
</style>
