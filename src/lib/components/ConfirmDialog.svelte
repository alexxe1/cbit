<script lang="ts">
  import { confirm } from "$lib/confirm.svelte";

  let dialog: HTMLDialogElement;

  $effect(() => {
    if (confirm.request && !dialog.open) dialog.showModal();
    else if (!confirm.request && dialog.open) dialog.close();
  });
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="confirm-title"
  aria-describedby="confirm-message"
  onclose={() => confirm.close(false)}
>
  <h2 id="confirm-title">{confirm.request?.title}</h2>
  <p id="confirm-message">{confirm.request?.message}</p>
  <div class="actions">
    <!-- svelte-ignore a11y_autofocus -->
    <button class="secondary" autofocus onclick={() => confirm.close(false)}>{confirm.request?.cancel}</button>
    <button class="primary" onclick={() => confirm.close(true)}>{confirm.request?.ok}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(420px, calc(100vw - 32px));
    padding: 20px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.45);
  }

  h2 {
    margin: 0 0 10px;
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    color: var(--text-muted);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 20px;
  }

  .secondary,
  .primary {
    padding: 6px 14px;
    border-radius: var(--radius-control);
  }

  .secondary {
    border: 1px solid var(--border);
  }

  .secondary:hover {
    background: var(--hover);
  }

  .primary {
    font-weight: 600;
    color: var(--bg);
    background: var(--text);
  }
</style>
