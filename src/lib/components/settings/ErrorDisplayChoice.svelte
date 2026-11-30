<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { settings, type ErrorDisplay } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const modes = $derived<{ id: ErrorDisplay; label: string; hint: string }[]>([
    { id: "inline", label: t.inline, hint: t.inlineHint },
    { id: "panel", label: t.panel, hint: t.panelHint },
    { id: "popup", label: t.popup, hint: t.popupHint },
  ]);
</script>

<div class="grid" role="radiogroup" aria-label={t.errorDisplay}>
  {#each modes as mode (mode.id)}
    <label class="choice">
      <input
        type="radio"
        name="error-display-{uid}"
        value={mode.id}
        checked={settings.values.errorDisplay === mode.id}
        onchange={() => settings.set("errorDisplay", mode.id)}
      />
      <!-- The same error drawn the way each mode shows it. -->
      <span class="mini" aria-hidden="true">
        <span><span class="type">int</span> <span class="squiggle">x</span>{#if mode.id === "inline"}<span class="message">expected ';'</span>{/if}</span>
        <span><span class="keyword">return</span> <span class="number">0</span>;</span>
        {#if mode.id === "panel"}<span class="panel">expected ';'</span>{/if}
        {#if mode.id === "popup"}<span class="popup">1 error</span>{/if}
      </span>
      <span class="choice-label">{mode.label}</span>
      <span class="choice-hint">{mode.hint}</span>
    </label>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }

  .mini {
    position: relative;
    display: flex;
    flex-direction: column;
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

  .squiggle {
    text-decoration: underline wavy var(--error);
  }

  .message {
    margin-left: 10px;
    color: var(--error);
    font-family: var(--font);
  }

  .panel {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    padding: 2px 8px;
    color: var(--error);
    font-family: var(--font);
    background: var(--bg);
    border-top: 1px solid var(--border);
  }

  .popup {
    position: absolute;
    top: 5px;
    right: 5px;
    padding: 2px 6px;
    color: var(--error);
    font-family: var(--font);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 5px;
  }

  .type {
    color: var(--syntax-type);
  }

  .keyword {
    color: var(--syntax-keyword);
  }

  .number {
    color: var(--syntax-number);
  }
</style>
