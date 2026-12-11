<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { languageServer } from "$lib/editor/languageServer.svelte";
  import { FORMAT_STYLES, settings, type FormatStyle } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const NAMES: Record<FormatStyle, string> = {
    Microsoft: "Allman (Microsoft)",
    WebKit: "K&R (WebKit)",
    LLVM: "LLVM",
    Google: "Google",
    Mozilla: "Mozilla",
    GNU: "GNU",
  };

  async function choose(style: string) {
    await settings.set("formatStyle", style as FormatStyle);
    await languageServer.restart();
  }
</script>

<select
  id="{uid}-style"
  aria-label={t.formatStyle}
  aria-describedby="{uid}-hint"
  value={settings.values.formatStyle}
  onchange={(e) => choose(e.currentTarget.value)}
>
  {#each FORMAT_STYLES as style (style)}
    <option value={style}>{NAMES[style]}{style === "Microsoft" ? ` (${t.recommendedLower})` : ""}</option>
  {/each}
</select>
<p class="hint" id="{uid}-hint">{t.formatStyleHint}</p>

<style>
  select {
    padding: 6px 10px;
    color: var(--text);
    font: inherit;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .hint {
    margin: 8px 0 0;
    color: var(--text-muted);
  }
</style>
