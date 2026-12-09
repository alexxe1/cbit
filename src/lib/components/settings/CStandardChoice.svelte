<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { languageServer } from "$lib/editor/languageServer.svelte";
  import { C_STANDARDS, C_STANDARD_LABELS } from "$lib/project/compilerFlags";
  import { settings } from "$lib/settings/settings.svelte";

  const uid = $props.id();
  const t = $derived(i18n.t.preferences);
  const gccDefault = $derived(
    build.defaultStandards.c
      ? format(i18n.t.projectSettings.standardDefaultIs, { standard: build.defaultStandards.c })
      : i18n.t.projectSettings.standardDefault,
  );

  async function choose(standard: string) {
    await settings.set("cStandard", standard);
    await languageServer.restart();
  }
</script>

<select
  id="{uid}-standard"
  aria-label={t.cStandard}
  aria-describedby="{uid}-hint"
  value={settings.values.cStandard}
  onchange={(e) => choose(e.currentTarget.value)}
>
  {#each C_STANDARDS as standard (standard)}
    <option value={standard}>
      {C_STANDARD_LABELS[standard]}{standard === "c99" ? ` (${t.recommendedLower})` : ""}
    </option>
  {/each}
  <option value="">{gccDefault}</option>
</select>
<p class="hint" id="{uid}-hint">{t.cStandardHint}</p>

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
