<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { importDialog } from "$lib/project/importDialog.svelte";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.dialogs);

  $effect(() => {
    if (importDialog.name !== null && !dialog.open) dialog.showModal();
    else if (importDialog.name === null && dialog.open) dialog.close();
  });
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="import-title"
  aria-describedby="import-explain"
  onclose={() => importDialog.close(false)}
>
  <h2 id="import-title">{format(t.importTitle, { name: importDialog.name ?? "" })}</h2>
  <p id="import-explain">{t.importExplain}</p>
  <div class="actions">
    <button class="secondary" onclick={() => importDialog.close(false)}>{t.cancel}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="primary" autofocus onclick={() => importDialog.close(true)}>{t.chooseFolder}</button>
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
