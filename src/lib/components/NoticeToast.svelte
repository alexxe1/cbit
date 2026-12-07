<script lang="ts">
  import { X } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { notice } from "$lib/notice.svelte";

  function runAction() {
    notice.action?.run();
    notice.dismiss();
  }
</script>

{#if notice.text}
  <div class="toast" role="status">
    <span class="text">{notice.text}</span>
    {#if notice.action}
      <button class="action" onclick={runAction}>{notice.action.label}</button>
    {/if}
    <button class="close" title={i18n.t.dialogs.close} aria-label={i18n.t.dialogs.close} onclick={() => notice.dismiss()}>
      <X size={14} strokeWidth={2.25} />
    </button>
  </div>
{/if}

<style>
  /* Like the update toast: fixed and never focused, so it doesn't take the keys from the editor. */
  .toast {
    position: fixed;
    right: 16px;
    bottom: 40px;
    z-index: 50;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: min(420px, calc(100vw - 32px));
    padding: 8px 8px 8px 14px;
    background: var(--bg);
    border: 1px solid var(--success);
    border-radius: var(--radius-panel);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }

  .text {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .action {
    flex-shrink: 0;
    padding: 4px 10px;
    color: var(--success);
    font-weight: 600;
    border-radius: var(--radius-control);
  }

  .action:hover {
    background: var(--hover);
  }

  .close {
    display: flex;
    flex-shrink: 0;
    padding: 4px;
    color: var(--text-muted);
    border-radius: 4px;
  }

  .close:hover {
    color: var(--text);
    background: var(--hover);
  }
</style>
