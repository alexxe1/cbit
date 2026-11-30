<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { cursor } from "$lib/editor/cursor.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";

  const ENCODING_NAMES: Record<string, string> = {
    "utf-8": "UTF-8",
    "utf-8-bom": "UTF-8 BOM",
    "windows-1252": "Windows-1252",
  };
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
      <span>{ENCODING_NAMES[workspace.active?.encoding ?? "utf-8"] ?? workspace.active?.encoding}</span>
      <span>{workspace.active?.crlf ? "CRLF" : "LF"}</span>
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
