<script lang="ts">
  import { untrack } from "svelte";
  import { CircleX, TriangleAlert, X } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { bottomPanel } from "$lib/panel.svelte";

  const SHOWN = 3;
  const problems = $derived(build.diagnostics.filter((d) => d.severity !== "note"));

  // The summary describes the code as it was built; once the user edits, it's out of date.
  let openedAt = 0;
  $effect(() => {
    // untrack: this effect must rerun when the popup opens, not on every edit.
    if (build.popupOpen) openedAt = untrack(() => workspace.revision);
  });
  $effect(() => {
    if (workspace.revision !== openedAt) build.popupOpen = false;
  });

  function showAll() {
    build.popupOpen = false;
    bottomPanel.show("problems");
  }
</script>

{#if build.popupOpen && build.summary}
  <div class="popup" role="status" aria-live="polite">
    <header>
      <span class="title {build.summary.kind}">{build.summary.text}</span>
      <button
        class="close"
        title={i18n.t.popup.close}
        aria-label={i18n.t.popup.close}
        onclick={() => (build.popupOpen = false)}
      >
        <X size={14} strokeWidth={2.25} />
      </button>
    </header>
    <ul>
      {#each problems.slice(0, SHOWN) as d}
        <li>
          <button
            class={d.severity}
            disabled={d.line === 0}
            onclick={() => workspace.goTo(d.file, d.line, d.column)}
          >
            {#if d.severity === "error"}<CircleX size={14} />{:else}<TriangleAlert size={14} />{/if}
            <span class="message">{d.message}</span>
          </button>
        </li>
      {/each}
    </ul>
    {#if problems.length > SHOWN}
      <p class="more">{format(i18n.t.popup.more, { count: problems.length - SHOWN })}</p>
    {/if}
    <button class="all" onclick={showAll}>{i18n.t.popup.showAll}</button>
  </div>
{/if}

<style>
  .popup {
    position: absolute;
    top: 12px;
    right: 16px;
    z-index: 5;
    width: min(340px, calc(100% - 32px));
    padding: 10px 12px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 6px;
  }

  .title {
    font-weight: 600;
  }

  .title.error {
    color: var(--error);
  }

  .title.warning {
    color: var(--warning);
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

  ul {
    margin: 0 -6px;
    padding: 0;
    list-style: none;
  }

  li button {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    padding: 3px 6px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  li button:not(:disabled):hover {
    background: var(--hover);
  }

  li button :global(svg) {
    flex-shrink: 0;
    align-self: center;
  }

  .error :global(svg) {
    color: var(--error);
  }

  .warning :global(svg) {
    color: var(--warning);
  }

  .message {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .more {
    margin: 4px 0 0;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .all {
    margin-top: 6px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .all:hover {
    color: var(--text);
  }
</style>
