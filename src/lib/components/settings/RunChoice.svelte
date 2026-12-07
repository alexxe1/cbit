<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { settings, type RunIn } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const places = $derived<{ id: RunIn; label: string }[]>([
    { id: "external", label: t.runExternal },
    { id: "integrated", label: t.runIntegrated },
  ]);
  // gdb on Windows can't use a console cbit opened, so it always opens one of its own.
  const windows = /Windows/.test(navigator.userAgent);
</script>

<div class="grid" role="radiogroup" aria-label={t.runIn}>
  {#each places as place (place.id)}
    <label class="choice">
      <input
        type="radio"
        name="run-in-{uid}"
        value={place.id}
        checked={settings.values.runIn === place.id}
        onchange={() => settings.set("runIn", place.id)}
      />
      <!-- The editor with the program's output where each option puts it. -->
      <span class="mini" aria-hidden="true">
        <span class="code"><span class="keyword">int</span> main(<span class="keyword">void</span>)</span>
        {#if place.id === "external"}
          <span class="window">Hola, mundo!</span>
        {:else}
          <span class="terminal">Hola, mundo!</span>
        {/if}
      </span>
      <span class="choice-label">{place.label}</span>
    </label>
  {/each}
</div>
{#if windows && settings.values.runIn === "integrated"}
  <p class="note">{t.debugOnWindows}</p>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .mini {
    position: relative;
    display: block;
    height: 66px;
    margin-bottom: 8px;
    padding: 6px 8px;
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 1.55;
    white-space: pre;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .window {
    position: absolute;
    top: 18px;
    right: 8px;
    padding: 12px 10px 4px;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 5px;
    box-shadow: inset 0 8px 0 var(--hover);
  }

  .terminal {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    padding: 2px 8px;
    color: var(--text);
    background: var(--bg);
    border-top: 1px solid var(--border);
  }

  .note {
    margin: 8px 0 0;
    color: var(--text-muted);
  }

  .keyword {
    color: var(--syntax-keyword);
  }
</style>
