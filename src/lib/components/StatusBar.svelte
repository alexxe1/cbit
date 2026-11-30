<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { themes } from "$lib/themes/themes.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { cursor } from "$lib/editor/cursor.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";

  function next<T>(list: T[], current: T): T {
    return list[(list.indexOf(current) + 1) % list.length];
  }

  // Temporary toggles until the preferences window exists.
  // Compare ids, not objects: $state may wrap objects in proxies.
  function cycleTheme() {
    const ids = themes.available.map((t) => t.id);
    settings.set("theme", next(ids, themes.current.id));
  }

  function cycleLanguage() {
    const codes = i18n.languages.map((l) => l.code);
    settings.set("language", next(codes, i18n.code));
  }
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
    <button title={i18n.t.status.changeTheme} onclick={cycleTheme}>{themes.current.name}</button>
    <button title={i18n.t.status.changeLanguage} onclick={cycleLanguage}>
      {i18n.code.toUpperCase()}
    </button>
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

  button {
    margin: -3px -6px;
    padding: 3px 6px;
    border-radius: 4px;
  }

  button:hover {
    color: var(--text);
    background: var(--hover);
  }
</style>
