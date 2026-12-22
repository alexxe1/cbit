<script lang="ts">
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { preferences, type PreferencesSection } from "$lib/settings/preferences.svelte";
  import { joinPath } from "$lib/project/project.svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { format } from "$lib/i18n/i18n.svelte";
  import { updates } from "$lib/updates.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { grading } from "$lib/exam/grading.svelte";

  const REPOSITORY = "https://github.com/alexxe1/cbit";
  const RELEASES = `${REPOSITORY}/releases/latest`;
  import LanguageChoice from "./settings/LanguageChoice.svelte";
  import ThemeChoice from "./settings/ThemeChoice.svelte";
  import FontChoice from "./settings/FontChoice.svelte";
  import ErrorDisplayChoice from "./settings/ErrorDisplayChoice.svelte";
  import RunChoice from "./settings/RunChoice.svelte";
  import CompilerChoice from "./settings/CompilerChoice.svelte";
  import CStandardChoice from "./settings/CStandardChoice.svelte";
  import FormatStyleChoice from "./settings/FormatStyleChoice.svelte";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.preferences);
  const sections = $derived<{ id: PreferencesSection; label: string }[]>([
    { id: "appearance", label: t.appearance },
    { id: "editor", label: t.editor },
    { id: "errors", label: t.errors },
    { id: "compiler", label: t.compiler },
    ...(settings.flatpak ? [] : [{ id: "run" as const, label: t.run }]),
    ...(settings.examLocked ? [] : [{ id: "exams" as const, label: i18n.t.examTools.section }]),
    { id: "about", label: t.about },
  ]);

  $effect(() => {
    if (preferences.open && !dialog.open) dialog.showModal();
    else if (!preferences.open && dialog.open) dialog.close();
  });

  $effect(() => {
    if (preferences.section === "about") updates.loadCurrentVersion();
  });

  const updateStatus = $derived.by(() => {
    if (!isTauri()) return t.onlyInApp;
    switch (updates.state) {
      case "checking": return t.checking;
      case "up-to-date": return t.upToDate;
      case "available": return format(t.updateAvailable, { version: updates.available ?? "" });
      case "failed": return t.checkFailed;
      default: return "";
    }
  });

  function openExamTool(mode: "prepare" | "review") {
    preferences.close();
    examTools.show(mode);
  }

  /** Preferences stay open if the file dialog is cancelled. */
  async function continueGrading() {
    if (await grading.openDialog()) preferences.close();
  }

  function openFolder() {
    if (settings.configFolder && !settings.examLocked) revealItemInDir(joinPath(settings.configFolder, "themes"));
  }
</script>

<dialog bind:this={dialog} aria-labelledby="preferences-title" onclose={() => preferences.close()}>
  <nav aria-labelledby="preferences-title">
    <h2 id="preferences-title">{t.title}</h2>
    {#each sections as section (section.id)}
      <button
        class:on={preferences.section === section.id}
        aria-current={preferences.section === section.id ? "page" : undefined}
        onclick={() => (preferences.section = section.id)}
      >
        {section.label}
      </button>
    {/each}
  </nav>

  <div class="body">
    <div class="content">
      {#if preferences.section === "appearance"}
        <h3>{t.theme}</h3>
        <ThemeChoice />
        <h3>{t.language}</h3>
        <LanguageChoice />
        {#if settings.configFolder}
          <h3>{t.extensions}</h3>
          <p class="hint">{t.extensionsHint}</p>
          <button class="secondary" onclick={openFolder}>{t.openFolder}</button>
        {/if}
      {:else if preferences.section === "editor"}
        <FontChoice />
        <h3>{t.formatStyle}</h3>
        <FormatStyleChoice />
      {:else if preferences.section === "errors"}
        <h3>{t.errorDisplay}</h3>
        <ErrorDisplayChoice />
      {:else if preferences.section === "compiler"}
        <h3>{t.compiler}</h3>
        <CompilerChoice />
        <h3>{t.cStandard}</h3>
        <CStandardChoice />
      {:else if preferences.section === "run"}
        <h3>{t.runIn}</h3>
        <RunChoice />
      {:else if preferences.section === "exams"}
        <h3>{i18n.t.examTools.section}</h3>
        <p class="hint">{i18n.t.examTools.explain}</p>
        <div class="buttons">
          <button class="secondary" onclick={() => openExamTool("prepare")}>{i18n.t.examTools.prepare}</button>
          <button class="secondary" onclick={() => openExamTool("review")}>{i18n.t.examTools.review}</button>
          <button class="secondary" onclick={continueGrading}>{i18n.t.examTools.continueGrading}</button>
        </div>
      {:else}
        <h3>cbit {updates.current ?? ""}</h3>
        <p class="about">{format(t.madeBy, { author: "alexe1" })}</p>
        <p class="about">
          {t.license}
          <button class="link" onclick={() => settings.examLocked || openUrl(REPOSITORY)}>{t.sourceCode}</button>
        </p>
        <h3>{t.updates}</h3>
        {#if settings.flatpak}
          <p class="hint">{t.updatesFromFlatpak}</p>
        {:else if settings.portable}
          <p class="hint">
            {t.updatesPortable}
            <button class="link" onclick={() => settings.examLocked || openUrl(RELEASES)}>{t.downloadPage}</button>
          </p>
        {:else}
          <label class="check">
            <input
              type="checkbox"
              checked={settings.values.checkUpdates}
              onchange={(e) => settings.set("checkUpdates", e.currentTarget.checked)}
            />
            {t.checkUpdates}
          </label>
          <div class="update-row">
            <button
              class="secondary"
              disabled={!isTauri() || updates.state === "checking" || updates.state === "downloading"}
              onclick={() => updates.check()}
            >
              {t.checkNow}
            </button>
            {#if updates.state === "available"}
              <button class="secondary" onclick={() => updates.install()}>{t.installUpdate}</button>
            {/if}
            <span class="hint" role="status">{updateStatus}</span>
          </div>
        {/if}
      {/if}
    </div>
    <footer>
      <button class="secondary" onclick={() => preferences.close()}>{t.close}</button>
    </footer>
  </div>
</dialog>

<style>
  dialog {
    display: none;
    width: min(720px, calc(100vw - 32px));
    height: min(560px, calc(100vh - 32px));
    padding: 0;
    overscroll-behavior: contain;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
  }

  dialog[open] {
    display: flex;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.45);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 170px;
    flex-shrink: 0;
    padding: 18px 10px;
    border-right: 1px solid var(--border);
  }

  h2 {
    margin: 0 10px 12px;
    font-size: 16px;
    font-weight: 600;
  }

  nav button {
    padding: 7px 10px;
    color: var(--text-muted);
    text-align: left;
    border-radius: var(--radius-control);
  }

  nav button:hover {
    color: var(--text);
    background: var(--hover);
  }

  nav button.on {
    color: var(--text);
    background: var(--active);
  }

  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .content {
    flex: 1;
    min-height: 0;
    padding: 18px 22px;
    overflow-y: auto;
  }

  h3 {
    margin: 18px 0 8px;
    font-size: inherit;
    font-weight: 600;
  }

  h3:first-child {
    margin-top: 0;
  }

  .hint {
    margin: 0 0 10px;
    color: var(--text-muted);
  }

  .about {
    margin: 0 0 6px;
  }

  .link {
    color: var(--info);
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 14px;
    cursor: pointer;
  }

  .check input {
    margin: 0;
    accent-color: var(--text);
  }

  .update-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }

  .update-row .hint {
    margin: 0;
  }

  .secondary:disabled {
    opacity: 0.5;
    cursor: default;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    padding: 12px 22px;
    border-top: 1px solid var(--border);
  }

  .secondary {
    padding: 6px 16px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .secondary:hover {
    background: var(--hover);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
