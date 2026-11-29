<script lang="ts">
  import { CircleX, Info, TriangleAlert } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import type { Diagnostic } from "$lib/editor/diagnostics";

  const icons = { error: CircleX, warning: TriangleAlert, note: Info };

  function location(d: Diagnostic) {
    if (d.line === 0) return i18n.t.panel.linker;
    const name = d.file.split(/[\\/]/).pop();
    return `${name}:${d.line}:${d.column}`;
  }
</script>

{#if build.diagnostics.length === 0}
  <p class="empty">{i18n.t.panel.noProblems}</p>
{:else}
  <ul>
    {#each build.diagnostics as d}
      {@const Icon = icons[d.severity]}
      <li class={d.severity}>
        <button
          disabled={d.line === 0}
          onclick={() => workspace.goTo(d.file, d.line, d.column)}
        >
          <span class="icon"><Icon size={15} strokeWidth={2} /></span>
          <span class="message">{d.message}</span>
          <span class="location">{location(d)}</span>
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .empty {
    margin: 0;
    color: var(--text-muted);
  }

  ul {
    margin: -4px -8px;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    align-items: baseline;
    gap: 10px;
    width: 100%;
    padding: 4px 8px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  button:not(:disabled):hover {
    background: var(--hover);
  }

  button:disabled {
    cursor: default;
  }

  .icon {
    align-self: center;
    display: flex;
  }

  .error .icon {
    color: var(--error);
  }

  .warning .icon {
    color: var(--warning);
  }

  .note .icon {
    color: var(--info);
  }

  /* Notes explain the diagnostic above them, so they sit indented and quieter. */
  .note button {
    padding-left: 32px;
    color: var(--text-muted);
  }

  .message {
    user-select: text;
  }

  .location {
    flex-shrink: 0;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }
</style>
