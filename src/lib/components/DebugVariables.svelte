<script lang="ts">
  import { ChevronRight, X } from "@lucide/svelte";
  import { debug, type Variable } from "$lib/debug/debugger.svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import DebugVariables from "./DebugVariables.svelte";

  let {
    variables,
    depth = 0,
    onremove,
  }: { variables: Variable[]; depth?: number; onremove?: (variable: Variable) => void } = $props();
</script>

<ul class="list" role={depth === 0 ? "tree" : "group"}>
  {#each variables as variable (variable.key)}
    {@const open = !!debug.expanded[variable.key]}
    <li
      role="treeitem"
      aria-expanded={variable.expandable ? open : undefined}
      aria-selected="false"
      class:removable={!!onremove}
    >
      <!-- The type is in the tooltip: it rarely matters and takes room. -->
      <button
        class="row"
        style:padding-left="calc(4px + {depth * 1.1}em)"
        title={variable.type ? `${variable.type} ${variable.name}` : variable.name}
        disabled={!variable.expandable}
        onclick={() => debug.toggle(variable)}
      >
        <span class="chevron" class:open class:hidden={!variable.expandable}>
          <ChevronRight size="1em" strokeWidth={2} />
        </span>
        <span class="name">{variable.name}</span>
        {#if variable.error}
          <span class="value error" title={variable.error}>
            {format(i18n.t.debug.cantEvaluate, { reason: variable.error })}
          </span>
        {:else}
          <span class="value" class:changed={variable.changed}>{variable.value}</span>
        {/if}
      </button>
      {#if onremove}
        <button
          class="remove"
          aria-label={format(i18n.t.debug.removeWatch, { expression: variable.name })}
          title={format(i18n.t.debug.removeWatch, { expression: variable.name })}
          onclick={() => onremove(variable)}
        >
          <X size="1em" strokeWidth={2} />
        </button>
      {/if}
      {#if open && debug.children[variable.handle]}
        <DebugVariables variables={debug.children[variable.handle]} depth={depth + 1} />
      {/if}
    </li>
  {/each}
</ul>

<style>
  .list {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .removable {
    position: relative;
  }

  .removable > .row {
    padding-right: 1.6em;
  }

  /* Over the row's end, shown on hover or focus so the values keep their room. */
  .remove {
    position: absolute;
    top: 0;
    right: 0;
    display: flex;
    align-items: center;
    height: 1.6em;
    padding: 0 4px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
    opacity: 0;
  }

  .removable:hover > .remove,
  .remove:focus-visible {
    opacity: 1;
  }

  .remove:hover {
    color: var(--text);
    background: var(--hover);
  }

  .row {
    display: flex;
    align-items: baseline;
    gap: 6px;
    width: 100%;
    padding-top: 2px;
    padding-bottom: 2px;
    padding-right: 6px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .row:not(:disabled):hover {
    background: var(--hover);
  }

  /* Rows without members aren't buttons in practice: no dimming. */
  .row:disabled {
    color: inherit;
    opacity: 1;
    cursor: default;
  }

  .chevron {
    display: flex;
    flex-shrink: 0;
    align-self: center;
    color: var(--text-muted);
    transition: transform 0.1s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .chevron.hidden {
    visibility: hidden;
  }

  .name {
    flex-shrink: 0;
  }

  .value {
    min-width: 0;
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: var(--debug-text-sm);
    color: var(--text-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The reason is worth reading whole. */
  .value.error {
    font-family: inherit;
    color: var(--error);
    white-space: normal;
  }

  /* What the last step changed: the one thing to look at. */
  .value.changed {
    color: var(--yellow);
  }
</style>
