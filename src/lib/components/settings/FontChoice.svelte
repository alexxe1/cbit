<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { CODE_FONTS, FONT_SIZE, settings, type CodeFont } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const fonts = $derived<{ id: CodeFont; name: string; hint?: string; recommended?: boolean }[]>([
    { id: "atkinson", name: "Atkinson Hyperlegible Mono", hint: t.atkinsonHint, recommended: true },
    { id: "jetbrains", name: "JetBrains Mono" },
    { id: "system", name: t.systemFont },
  ]);
</script>

<fieldset>
  <legend>{t.font}</legend>
  <div class="fonts">
    {#each fonts as font (font.id)}
      <label class="choice">
        <input
          type="radio"
          name="code-font-{uid}"
          value={font.id}
          checked={settings.values.codeFont === font.id}
          onchange={() => settings.set("codeFont", font.id)}
        />
        <span style:font-family={CODE_FONTS[font.id]}>{font.name}</span>
        {#if font.recommended}<span class="recommended">{t.recommended}</span>{/if}
        {#if font.hint}<span class="choice-hint">{font.hint}</span>{/if}
      </label>
    {/each}
  </div>
</fieldset>

<!-- Only JetBrains Mono has ligatures; with the other fonts the option would do nothing. -->
{#if settings.values.codeFont === "jetbrains"}
  <label class="ligatures">
    <input
      type="checkbox"
      checked={settings.values.ligatures}
      onchange={(e) => settings.set("ligatures", e.currentTarget.checked)}
    />
    <span>
      {t.ligatures} <span class="example" aria-hidden="true">!= &lt;= -&gt;</span>
      <span class="choice-hint">{t.ligaturesHint}</span>
    </span>
  </label>
{/if}

<label class="size" for="code-size-{uid}">
  {t.size} <span class="value">{format(t.sizeValue, { size: settings.values.fontSize })}</span>
</label>
<div class="slider">
  <span class="small" aria-hidden="true">A</span>
  <input
    id="code-size-{uid}"
    name="code-size"
    type="range"
    min={FONT_SIZE.min}
    max={FONT_SIZE.max}
    step="1"
    value={settings.values.fontSize}
    oninput={(e) => settings.set("fontSize", Number(e.currentTarget.value))}
  />
  <span class="large" aria-hidden="true">A</span>
</div>

<!-- l1 and O0 are deliberate: they show how well each font tells similar characters apart. -->
<pre class="sample" aria-hidden="true"><span class="type">int</span> l1 = <span class="number">10</span>, O0 = <span class="number">0</span>;
<span class="function">printf</span>(<span class="string">"%d\n"</span>, l1 + O0);</pre>

<style>
  fieldset {
    margin: 0 0 16px;
    padding: 0;
    border: none;
  }

  legend,
  .size {
    display: block;
    padding: 0;
    margin-bottom: 8px;
    font-weight: 600;
  }

  .fonts {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .recommended {
    margin-left: 8px;
    color: var(--success);
    font-size: var(--text-sm);
  }

  .value {
    margin-left: 4px;
    color: var(--text-muted);
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .slider {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
    color: var(--text-muted);
  }

  .slider input {
    flex: 1;
    accent-color: var(--text);
  }

  .large {
    font-size: 18px;
  }

  .ligatures {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    margin: -4px 0 16px;
    cursor: pointer;
  }

  .ligatures input {
    margin: 3px 0 0;
    accent-color: var(--text);
  }

  .example {
    margin-left: 6px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-variant-ligatures: var(--code-ligatures);
    font-feature-settings: var(--code-features);
  }

  .sample {
    font-variant-ligatures: var(--code-ligatures);
    font-feature-settings: var(--code-features);
    margin: 0;
    padding: 10px 12px;
    overflow-x: auto;
    font-family: var(--font-mono);
    font-size: var(--text-code);
    line-height: 1.6;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
  }

  .type {
    color: var(--syntax-type);
  }

  .number {
    color: var(--syntax-number);
  }

  .function {
    color: var(--syntax-function);
  }

  .string {
    color: var(--syntax-string);
  }
</style>
