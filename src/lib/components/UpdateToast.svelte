<script lang="ts">
  import { X } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { updates } from "$lib/updates.svelte";

  const t = $derived(i18n.t.updates);
</script>

{#if updates.toastOpen && updates.state === "available"}
  <div class="toast" role="status">
    <header>
      <span class="title">{format(t.available, { version: updates.available ?? "" })}</span>
      <button class="close" title={t.later} aria-label={t.later} onclick={() => updates.dismissToast()}>
        <X size={14} strokeWidth={2.25} />
      </button>
    </header>
    <div class="actions">
      <button class="primary" onclick={() => updates.install()}>{t.toastView}</button>
      <button class="secondary" onclick={() => updates.dismissToast()}>{t.later}</button>
    </div>
  </div>
{/if}

<style>
  /* Fixed, and never focused: it must not take the keys away from someone who is typing. */
  .toast {
    position: fixed;
    right: 16px;
    bottom: 40px;
    z-index: 50;
    width: min(300px, calc(100vw - 32px));
    padding: 10px 12px;
    background: var(--bg);
    border: 1px solid var(--info);
    border-radius: var(--radius-panel);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 10px;
  }

  .title {
    color: var(--info);
    font-weight: 600;
  }

  .close {
    display: flex;
    padding: 2px;
    color: var(--text-muted);
    border-radius: 4px;
  }

  .close:hover {
    color: var(--text);
    background: var(--hover);
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .primary,
  .secondary {
    padding: 4px 12px;
    border-radius: var(--radius-control);
  }

  .primary {
    font-weight: 600;
    color: var(--bg);
    background: var(--info);
  }

  .secondary {
    border: 1px solid var(--border);
  }

  .secondary:hover {
    background: var(--hover);
  }
</style>
