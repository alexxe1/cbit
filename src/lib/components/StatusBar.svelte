<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { cursor } from "$lib/editor/cursor.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";
</script>

<footer class="status">
  {#if build.compilerVersion === null}
    <span class="missing">{i18n.t.status.compilerMissing}</span>
  {:else}
    <span>gcc {build.compilerVersion ?? ""}</span>
  {/if}
  <div class="right">
    {#if workspace.activeId !== null}
      <span>{format(i18n.t.status.position, { line: cursor.line, column: cursor.column })}</span>
      <span>C</span>
      <span>UTF-8</span>
    {/if}
  </div>
</footer>

<style>
  .status {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 4px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .missing {
    color: var(--error);
  }

  .right {
    display: flex;
    align-items: center;
    gap: 18px;
  }

</style>
