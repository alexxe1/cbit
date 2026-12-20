<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { cursor } from "$lib/editor/cursor.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";
  import { languageServer } from "$lib/editor/languageServer.svelte";
  import { updates } from "$lib/updates.svelte";

  const language = $derived.by(() => {
    const name = workspace.active?.name ?? "";
    if (/\.[ch]$/i.test(name)) return "C";
    if (/\.(cc|cpp|cxx|c\+\+|hh|hpp|hxx)$/i.test(name)) return "C++";
    if (/\.cbit$/i.test(name)) return "TOML";
    return null;
  });

  const clangd = $derived.by(() => {
    const t = i18n.t.status;
    switch (languageServer.status) {
      case "starting": return { text: t.clangdStarting, hint: t.clangdReadyHint };
      case "ready": return { text: t.clangdReady, hint: t.clangdReadyHint };
      case "unavailable": return { text: t.clangdMissing, hint: t.clangdMissingHint };
      case "stopped": return { text: t.clangdStopped, hint: t.clangdStoppedHint, warning: true };
      default: return null;
    }
  });

  const ENCODING_NAMES: Record<string, string> = {
    "utf-8": "UTF-8",
    "utf-8-bom": "UTF-8 BOM",
    "windows-1252": "Windows-1252",
  };
</script>

<footer class="status">
  <div class="group">
    {#if build.compilerVersion === null}
      <span class="missing">{i18n.t.status.compilerMissing}</span>
    {:else}
      <span>{build.compilerVersion ?? ""}</span>
    {/if}
    {#if clangd}
      <span class:warning={clangd.warning} title={clangd.hint}>{clangd.text}</span>
    {/if}
    {#if updates.state === "available"}
      <button class="update" title={i18n.t.updates.availableHint} onclick={() => updates.install()}>
        {format(i18n.t.updates.available, { version: updates.available ?? "" })}
      </button>
    {:else if updates.state === "downloading"}
      <span role="status">{format(i18n.t.updates.downloading, { percent: Math.round(updates.progress * 100) })}</span>
    {/if}
  </div>
  <div class="group">
    {#if workspace.activeId !== null && !workspace.active?.viewer}
      <span>{format(i18n.t.status.position, { line: cursor.line, column: cursor.column })}</span>
      {#if language}<span>{language}</span>{/if}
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
    /* Line and column numbers keep their width as they change. */
    font-variant-numeric: tabular-nums;
  }

  .missing {
    color: var(--error);
  }

  .update {
    color: var(--info);
    font-size: inherit;
  }

  .update:hover {
    text-decoration: underline;
  }

  .warning {
    color: var(--warning);
  }

  .group {
    display: flex;
    align-items: center;
    gap: 18px;
  }

</style>
