<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { themes } from "$lib/themes/themes.svelte";
  import { chalkboard, notebook } from "$lib/themes/builtin";
  import { settings } from "$lib/settings/settings.svelte";

  const builtIn = [chalkboard.id, notebook.id];
  const uid = $props.id();
</script>

<!-- Each card previews code in that theme's own colors, so user themes preview correctly too. -->
<div class="grid" role="radiogroup" aria-label={i18n.t.preferences.theme}>
  {#each themes.available as theme (theme.id)}
    <label class="choice">
      <input
        type="radio"
        name="theme-{uid}"
        value={theme.id}
        checked={settings.values.theme === theme.id}
        onchange={() => settings.set("theme", theme.id)}
      />
      <span
        class="preview"
        style:background={theme.ui.surface}
        style:color={theme.ui.text}
        style:border-left-color={theme.ui.margin}
        aria-hidden="true"
      >
        <span class="line"
          ><span style:color={theme.syntax.type}>int</span> <span style:color={theme.syntax.function}>main</span>(<span
            style:color={theme.syntax.type}>void</span
          >)</span
        >
        <span class="line">{"{"}</span>
        <span class="line indent"
          ><span style:color={theme.syntax.keyword}>return</span> <span style:color={theme.syntax.number}>0</span
          >;</span
        >
        <span class="line">{"}"}</span>
      </span>
      <span class="choice-label">{theme.name}</span>
      {#if !builtIn.includes(theme.id)}<span class="yours">{i18n.t.preferences.yours}</span>{/if}
    </label>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 10px;
  }

  .preview {
    display: block;
    margin-bottom: 8px;
    padding: 8px 10px;
    font-family: "Atkinson Hyperlegible Mono", monospace;
    font-size: 12px;
    line-height: 1.55;
    border-left: 1px solid transparent;
    border-radius: var(--radius-control);
  }

  .line {
    display: block;
    white-space: pre;
  }

  .indent {
    padding-left: 4ch;
  }

  .yours {
    margin-left: 6px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }
</style>
