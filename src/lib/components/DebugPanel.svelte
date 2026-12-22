<script lang="ts">
  import { tick } from "svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { debug, statusText } from "$lib/debug/debugger.svelte";
  import DebugVariables from "./DebugVariables.svelte";

  const t = $derived(i18n.t.debug);
  let adding = $state("");
  let watchList: HTMLElement | undefined = $state();

  /** While the program runs there are no values yet: the expressions alone. */
  const watches = $derived(
    debug.status === "paused"
      ? debug.watches
      : debug.watchExpressions.map((name) => ({
          handle: `watch/${name}`,
          key: `watch/${name}`,
          name,
          value: "",
          type: "",
          expandable: false,
          changed: false,
        })),
  );

  async function add(event: KeyboardEvent) {
    if (event.key === "Enter" && adding.trim()) {
      const text = adding;
      adding = "";
      await debug.addWatch(text);
      // The new one goes last: show it.
      await tick();
      watchList?.scrollTo({ top: watchList.scrollHeight });
    } else if (event.key === "Escape") {
      adding = "";
    }
  }
</script>

<aside class="panel" aria-label={t.panel}>
  <p class="status" class:crashed={debug.signal} role="status">{statusText()}</p>

  <h2>{t.watches}</h2>
  <div class="section watches">
    <div class="watch-list" bind:this={watchList}>
      <DebugVariables variables={watches} onremove={(watch) => debug.removeWatch(watch.name)} />
    </div>
    <input
      class="add"
      type="text"
      spellcheck="false"
      autocomplete="off"
      placeholder={`+ ${t.addWatch}`}
      aria-label={t.addWatchLabel}
      bind:value={adding}
      onkeydown={add}
    />
  </div>

  <h2>{t.variables}</h2>
  <div class="section variables">
    {#if debug.status === "paused"}
      {#if debug.variables.length > 0}
        <DebugVariables variables={debug.variables} />
      {:else}
        <p class="empty">{t.noVariables}</p>
      {/if}
    {/if}
  </div>

  <h2>{t.callStack}</h2>
  <ol class="section stack">
    {#if debug.status === "paused"}
      {#each debug.frames as frame (frame.level)}
        <li>
          <button
            class="frame"
            class:selected={frame.level === debug.selectedFrame}
            aria-current={frame.level === debug.selectedFrame ? "true" : undefined}
            disabled={!frame.path}
            onclick={() => debug.selectFrame(frame.level)}
          >
            <span class="func">{frame.func}</span>
            {#if frame.file && frame.line}
              <span class="where">{frame.file.split(/[\\/]/).pop()}:{frame.line}</span>
            {/if}
          </button>
        </li>
      {/each}
    {/if}
  </ol>
</aside>

<style>
  /* On the desk, like the file tree: only the editor is a sheet. */
  /* Sized from the code's font, so zooming the code (Ctrl+=) zooms this too: it's what a
     projector needs while debugging. At the default zoom it's the usual UI size. */
  .panel {
    --debug-text: calc(var(--text-code) - 2px);
    --debug-text-sm: calc(var(--text-code) - 3.5px);
    font-size: var(--debug-text);
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .status {
    margin: 2px 0 10px;
    padding: 0 4px;
    color: var(--text-muted);
  }

  .status.crashed {
    color: var(--error);
  }

  h2 {
    margin: 0 0 4px;
    padding: 0 4px;
    font-size: var(--debug-text);
    font-weight: 600;
  }

  .section {
    min-height: 0;
    margin: 0 0 12px;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  /* The list scrolls; the field to add one stays in view below it. */
  .watches {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    max-height: 50%;
    overflow: hidden;
  }

  .watch-list {
    min-height: 0;
    overflow-y: auto;
  }

  .add {
    flex-shrink: 0;
    width: calc(100% - 8px);
    margin: 4px 4px 0;
    padding: 2px 6px;
    font: inherit;
    font-family: var(--font-mono);
    font-size: var(--debug-text-sm);
    color: var(--text);
    background: transparent;
    border: 1px dashed var(--text-muted);
    border-radius: var(--radius-control);
  }

  .add::placeholder {
    font-family: var(--font);
    color: var(--text-muted);
  }

  .add:focus {
    border-style: solid;
  }

  /* The stack follows the variables; either one scrolls when it gets long. */
  .variables {
    flex: 0 1 auto;
  }

  .stack {
    flex: 0 1 auto;
    max-height: 35%;
  }

  .empty {
    margin: 0;
    padding: 0 4px;
    color: var(--text-muted);
  }

  .frame {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    padding: 2px 6px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .frame:not(:disabled):hover {
    background: var(--hover);
  }

  .frame.selected {
    background: var(--active);
  }

  /* Functions without source (libc) can't be shown, only listed. */
  .frame:disabled {
    color: var(--text-muted);
    cursor: default;
  }

  .func {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .where {
    flex-shrink: 0;
    font-size: var(--debug-text-sm);
    color: var(--text-muted);
  }
</style>
