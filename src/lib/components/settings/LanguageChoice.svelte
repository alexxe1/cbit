<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/settings/settings.svelte";

  const uid = $props.id();
</script>

<div class="row" role="radiogroup" aria-label={i18n.t.preferences.language}>
  {#each i18n.languages as language (language.code)}
    <label class="choice" lang={language.code}>
      <input
        type="radio"
        name="language-{uid}"
        value={language.code}
        checked={settings.values.language === language.code}
        onchange={() => settings.set("language", language.code)}
      />
      {language.name}
    </label>
  {/each}
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .choice {
    padding: 6px 14px;
  }
</style>
