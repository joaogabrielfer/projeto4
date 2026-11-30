<script lang="ts">
  import { confirmDialog } from '../lib/confirm.svelte';

  let dialog: HTMLDialogElement | undefined = $state();
  const req = $derived(confirmDialog.request);

  $effect(() => {
    if (!dialog) return;
    if (req && !dialog.open) dialog.showModal();
    if (!req && dialog.open) dialog.close();
  });
</script>

<dialog
  bind:this={dialog}
  class="dialog"
  aria-labelledby="confirm-title"
  aria-describedby="confirm-message"
  oncancel={(e) => {
    e.preventDefault();
    confirmDialog.settle(false);
  }}
  onclick={(e) => {
    if (e.target === dialog) confirmDialog.settle(false);
  }}
>
  {#if req}
    <div class="dialog-body">
      <h2 id="confirm-title" class="dialog-title">{req.title}</h2>
      <p id="confirm-message" class="dialog-message">{req.message}</p>
      <div class="dialog-actions">
        <button type="button" class="btn btn-secondary" onclick={() => confirmDialog.settle(false)}>
          {req.cancelLabel ?? 'Voltar'}
        </button>
        <button
          type="button"
          class="btn {req.tone === 'danger' ? 'btn-danger' : 'btn-primary'}"
          onclick={() => confirmDialog.settle(true)}
        >
          {req.confirmLabel}
        </button>
      </div>
    </div>
  {/if}
</dialog>

<style>
  .dialog {
    width: min(420px, calc(100vw - 2rem));
    padding: 0;
    border: none;
    border-radius: var(--r-card);
    background: var(--surface);
    color: var(--ink);
    box-shadow:
      0 30px 70px -20px rgba(10, 21, 48, 0.45),
      0 0 0 1px rgba(13, 20, 36, 0.06);
  }

  .dialog[open] {
    animation: dialog-in 0.32s var(--ease-spring);
  }

  .dialog::backdrop {
    background: rgba(10, 21, 48, 0.4);
    backdrop-filter: blur(2px);
  }

  .dialog-body {
    padding: 1.6rem;
  }

  .dialog-title {
    font-size: 1.4rem;
    font-weight: 700;
  }

  .dialog-message {
    margin-top: 0.6rem;
    color: var(--ink-2);
  }

  .dialog-actions {
    display: flex;
    flex-direction: column-reverse;
    gap: 0.5rem;
    margin-top: 1.5rem;
  }

  @media (min-width: 480px) {
    .dialog-actions {
      flex-direction: row;
      justify-content: flex-end;
    }
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(12px) scale(0.95);
    }
  }
</style>
