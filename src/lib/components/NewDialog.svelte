<script lang="ts">
  import { FileCode, FolderPlus } from "@lucide/svelte";
  import { pickFolder } from "$lib/fileDialogs";
  import { homeDir } from "@tauri-apps/api/path";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { joinPath, project } from "$lib/project/project.svelte";
  import { newDialog } from "$lib/project/newDialog.svelte";
  import { settings } from "$lib/settings/settings.svelte";

  const LOCATION_KEY = "cbit.projectsDir";
  // Same rule as is_valid_name in src-tauri/src/project.rs.
  const VALID_NAME = /^[\p{L}\p{N} ._-]{1,64}$/u;

  const uid = $props.id();
  let dialog: HTMLDialogElement;
  let nameInput = $state<HTMLInputElement>();
  let name = $state("");
  let location = $state("");
  let error = $state("");
  let creating = $state(false);

  const t = $derived(i18n.t.newDialog);
  const feedback = $derived.by(() => {
    if (!location) return t.noLocation;
    const trimmed = name.trim();
    return trimmed ? format(t.creates, { path: joinPath(location, trimmed) }) : format(t.createsIn, { path: location });
  });

  $effect(() => {
    if (newDialog.open && !dialog.open) {
      name = "";
      error = "";
      dialog.showModal();
      // The browser focuses the first control, C, even when C++ is the one selected: its focus
      // ring next to C++'s selection looked like two choices.
      if (newDialog.step === "choose") dialog.querySelector<HTMLInputElement>(".languages input:checked")?.focus();
      loadLocation();
    } else if (!newDialog.open && dialog.open) {
      dialog.close();
    }
  });

  async function loadLocation() {
    if (location) return;
    try {
      location = localStorage.getItem(LOCATION_KEY) ?? "";
    } catch {
      location = "";
    }
    if (!location) {
      try {
        location = await homeDir();
      } catch {
        location = "";
      }
    }
  }

  function showEnd(node: HTMLElement) {
    void location; // runs again when the location changes
    requestAnimationFrame(() => (node.scrollLeft = node.scrollWidth)); // after the new text is laid out
  }

  async function chooseLocation() {
    const selected = await pickFolder(location || undefined);
    if (selected) {
      location = selected;
      error = "";
    }
  }

  function newFile() {
    newDialog.close();
    workspace.newFile(settings.values.codeLanguage);
  }

  async function createProject(event: SubmitEvent) {
    event.preventDefault();
    const trimmed = name.trim();
    if (!VALID_NAME.test(trimmed) || trimmed.startsWith(".")) {
      error = t.invalidName;
      nameInput?.focus();
      return;
    }
    if (!location) {
      error = t.noLocation;
      return;
    }

    creating = true;
    const failure = await project.create(location, trimmed, settings.values.codeLanguage === "cpp");
    creating = false;

    if (failure === "already-exists") error = t.alreadyExists;
    else if (failure === "invalid-name") error = t.invalidName;
    else if (failure) error = failure;
    if (failure) {
      nameInput?.focus();
    } else {
      try {
        localStorage.setItem(LOCATION_KEY, location);
      } catch {
        // Remembering the folder is a convenience; nothing to do if storage is unavailable.
      }
      newDialog.close();
    }
  }
</script>

{#snippet languageChoice()}
  <fieldset class="languages">
    <legend class="field-label">{t.language}</legend>
    {#each [{ id: "c", name: "C" }, { id: "cpp", name: "C++" }] as const as language (language.id)}
      <label class="choice">
        <input
          type="radio"
          name="new-language-{uid}"
          value={language.id}
          checked={settings.values.codeLanguage === language.id}
          onchange={() => settings.set("codeLanguage", language.id)}
        />
        <span class="choice-label">{language.name}</span>
      </label>
    {/each}
  </fieldset>
{/snippet}

<dialog bind:this={dialog} aria-labelledby="new-dialog-title" onclose={() => newDialog.close()}>
  {#if newDialog.step === "choose"}
    <h2 id="new-dialog-title">{t.title}</h2>
    {@render languageChoice()}
    <div class="options">
      <button class="option" onclick={() => (newDialog.step = "project")}>
        <FolderPlus size={22} strokeWidth={1.5} />
        <span class="text">
          <span class="label">{t.project} <span class="badge">{t.recommended}</span></span>
          <span class="hint">{t.projectHint}</span>
        </span>
      </button>
      <button class="option" onclick={newFile}>
        <FileCode size={22} strokeWidth={1.5} />
        <span class="text">
          <span class="label">{t.file}</span>
          <span class="hint">{t.fileHint}</span>
        </span>
      </button>
    </div>
    <div class="actions">
      <button class="secondary" onclick={() => newDialog.close()}>{i18n.t.dialogs.cancel}</button>
    </div>
  {:else}
    <h2 id="new-dialog-title">{t.project}</h2>
    <!-- Also here: the sidebar's "New project" opens this step directly. -->
    {@render languageChoice()}
    <form onsubmit={createProject}>
      <label for="project-name">{t.name}</label>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="project-name"
        name="project-name"
        bind:this={nameInput}
        bind:value={name}
        autofocus
        spellcheck="false"
        autocomplete="off"
        placeholder="tp1"
        aria-invalid={!!error}
        aria-describedby="project-feedback"
        oninput={() => (error = "")}
      />

      <span class="field-label">{t.location}</span>
      <div class="location">
        <span class="path" title={location} {@attach showEnd}>{location}</span>
        <button type="button" class="secondary" onclick={chooseLocation}>{t.change}</button>
      </div>

      <p id="project-feedback" class="feedback" class:error={!!error} aria-live="polite">
        {error || feedback}
      </p>

      <div class="actions">
        {#if !project.current}
          <button type="button" class="secondary" onclick={() => (newDialog.step = "choose")}>
            {t.back}
          </button>
        {/if}
        <button type="button" class="secondary" onclick={() => newDialog.close()}>
          {i18n.t.dialogs.cancel}
        </button>
        <button type="submit" class="primary" disabled={creating}>
          {creating ? t.creating : t.create}
        </button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 32px));
    padding: 20px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
  }

  dialog {
    overscroll-behavior: contain;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.45);
  }

  h2 {
    margin: 0 0 14px;
    font-size: 16px;
    font-weight: 600;
  }

  .languages {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 12px;
    padding: 0;
    border: none;
  }

  .languages legend {
    float: left;
    margin: 0 8px 0 0;
  }

  .languages .choice {
    min-width: 64px;
    padding: 5px 12px;
    text-align: center;
  }

  .options {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .option {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    padding: 12px;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
  }

  /* The project's longer hint squeezed its icon. */
  .option > :global(svg) {
    flex-shrink: 0;
  }

  .option:hover {
    background: var(--hover);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .label {
    font-weight: 600;
  }

  .badge {
    margin-left: 6px;
    color: var(--success);
    font-size: var(--text-sm);
    font-weight: 400;
  }

  .hint {
    color: var(--text-muted);
    line-height: 1.4;
  }

  form {
    display: flex;
    flex-direction: column;
  }

  label,
  .field-label {
    margin-bottom: 6px;
    color: var(--text-muted);
  }

  .field-label {
    margin-top: 14px;
  }

  input {
    padding: 7px 10px;
    color: var(--text);
    font: inherit;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  input:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -1px;
  }

  input[aria-invalid="true"] {
    border-color: var(--error);
  }

  .location {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  /* A long path scrolls sideways instead of being cut; it starts at the end, the useful part. */
  .path {
    flex: 1;
    min-width: 0;
    /* Room below the text: on Linux the scrollbar is drawn over the content otherwise. */
    padding-bottom: 8px;
    overflow-x: auto;
    white-space: nowrap;
    scrollbar-width: thin;
  }

  .feedback {
    margin: 14px 0 0;
    overflow-wrap: anywhere;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .feedback.error {
    color: var(--error);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 20px;
  }

  .secondary,
  .primary {
    padding: 6px 14px;
    border-radius: var(--radius-control);
  }

  .secondary {
    border: 1px solid var(--border);
  }

  .secondary:hover {
    background: var(--hover);
  }

  .primary {
    font-weight: 600;
    color: var(--bg);
    background: var(--text);
  }

  .primary:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
