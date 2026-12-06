<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { compilers } from "$lib/build/compilers.svelte";
  import { settings } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const chosen = $derived(settings.values.compiler);
  const missing = $derived(chosen !== "" && compilers.loaded && !compilers.list.some((c) => c.path === chosen));
</script>

<div class="list" role="radiogroup" aria-label={t.compiler}>
  <label class="choice">
    <input
      type="radio"
      name="compiler-{uid}"
      value=""
      checked={chosen === "" || missing}
      onchange={() => compilers.choose("")}
    />
    <span class="choice-label">{t.compilerAutomatic}</span>
    {#if build.compilerVersion}
      <span class="choice-hint">{format(t.compilerAutomaticHint, { name: build.compilerVersion })}</span>
    {/if}
    {#if missing}<span class="choice-hint">{t.compilerMissing}</span>{/if}
  </label>

  {#each compilers.others as compiler (compiler.path)}
    <label class="choice">
      <input
        type="radio"
        name="compiler-{uid}"
        value={compiler.path}
        checked={chosen === compiler.path}
        onchange={() => compilers.choose(compiler.path)}
      />
      <span class="choice-label">{compiler.name}</span>
      <span class="choice-hint path">{compiler.path}</span>
    </label>
  {/each}
</div>

{#if compilers.loaded && compilers.others.length === 0}
  <p class="none">{t.compilerNone}</p>
{/if}
<button class="search" onclick={() => compilers.search()} disabled={compilers.searching}>
  {compilers.searching ? t.compilerSearching : t.compilerSearch}
</button>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .path {
    overflow-wrap: anywhere;
  }

  .none {
    margin: 10px 0 0;
    color: var(--text-muted);
  }

  .search {
    margin-top: 12px;
    padding: 5px 14px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .search:hover:not(:disabled) {
    background: var(--hover);
  }

  .search:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
