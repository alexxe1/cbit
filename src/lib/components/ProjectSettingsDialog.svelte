<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import { tick } from "svelte";
  import { Plus, X } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { project } from "$lib/project/project.svelte";
  import { projectSettings } from "$lib/project/projectSettings.svelte";
  import {
    CPP_STANDARDS,
    C_STANDARDS,
    WARNING_FLAGS,
    joinFlags,
    splitFlags,
    type FlagChoices,
  } from "$lib/project/compilerFlags";
  import type { Entry } from "$lib/project/project.svelte";
  import { isWithinPath, samePath, workspace } from "$lib/editor/workspace.svelte";
  import { languageServer } from "$lib/editor/languageServer.svelte";

  type Settings = { name: string; flags: string[]; libs: string[]; includeDirs: string[] };

  let dialog: HTMLDialogElement;
  let libInput = $state<HTMLInputElement>();
  let nameInput: HTMLInputElement;
  const uid = $props.id();
  const t = $derived(i18n.t.projectSettings);

  let file = $state("");
  let name = $state("");
  let choices = $state<FlagChoices>({ warnings: [], standard: "", cppStandard: "", debug: false, other: "" });
  let libs = $state<string[]>([]);
  let includeDirs = $state<string[]>([]);
  let addingLib = $state(false);
  let newLib = $state("");
  let libError = $state("");
  let folderError = $state("");
  let error = $state("");
  let saving = $state(false);

  const warningLabels = $derived<Record<string, string>>({ "-Wall": t.wall, "-Wextra": t.wextra, "-Werror": t.werror });
  const standardLabels: Record<string, string> = { c89: "C89 (ANSI)", c99: "C99", c11: "C11", c17: "C17" };

  /** Only projects with C++ (or C) files see that language's standard. */
  function hasFiles(entries: Entry[], extension: RegExp): boolean {
    return entries.some((entry) => (entry.isDir ? hasFiles(entry.children, extension) : extension.test(entry.name)));
  }
  const showCStandard = $derived(hasFiles(project.tree, /\.c$/i) || !!choices.standard);
  const showCppStandard = $derived(hasFiles(project.tree, /\.(cc|cpp|cxx|c\+\+)$/i) || !!choices.cppStandard);
  const libLabels = $derived<Record<string, string>>({ m: t.libMath, pthread: t.libThreads });

  $effect(() => {
    if (projectSettings.open && !dialog.open) load();
    else if (!projectSettings.open && dialog.open) dialog.close();
  });

  // Closing the project leaves nothing to edit.
  $effect(() => {
    if (!project.current) projectSettings.close();
  });

  async function load() {
    if (!project.current) return projectSettings.close();
    file = project.current.file;
    try {
      const settings = await invoke<Settings>("read_project_settings", { file });
      name = settings.name;
      choices = splitFlags(settings.flags);
      libs = settings.libs;
      includeDirs = settings.includeDirs;
    } catch (e) {
      projectSettings.close();
      workspace.openPath(file); // a .cbit that doesn't parse can still be fixed as text
      console.warn("Couldn't read the project settings:", e);
      return;
    }
    error = libError = folderError = newLib = "";
    addingLib = false;
    dialog.showModal();
  }

  function toggleWarning(flag: (typeof WARNING_FLAGS)[number], on: boolean) {
    choices.warnings = on ? [...choices.warnings, flag] : choices.warnings.filter((f) => f !== flag);
  }

  async function addFolder() {
    folderError = "";
    const root = project.current?.root;
    if (!root) return;
    const picked = await open({ directory: true, defaultPath: root });
    if (typeof picked !== "string" || samePath(picked, root)) return;
    if (!isWithinPath(picked, root)) {
      folderError = t.folderOutside;
      return;
    }
    const relative = picked.slice(root.length + 1).replace(/\\/g, "/");
    if (!includeDirs.includes(relative)) includeDirs = [...includeDirs, relative];
  }

  async function startAddingLib() {
    addingLib = true;
    await tick();
    libInput?.focus();
  }

  function addLib() {
    const lib = newLib.trim().replace(/^-l/, "");
    if (!lib) {
      addingLib = false;
      return;
    }
    if (!/^[A-Za-z0-9_+.][A-Za-z0-9_+.-]*$/.test(lib)) {
      libError = t.invalidLib;
      return;
    }
    if (!libs.includes(lib)) libs = [...libs, lib];
    newLib = "";
    addingLib = false;
  }

  function onLibKey(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault(); // not the form's submit
      addLib();
    } else if (event.key === "Escape") {
      event.preventDefault(); // not the dialog's close
      newLib = libError = "";
      addingLib = false;
    }
  }

  function editAsText() {
    projectSettings.close();
    workspace.openPath(file);
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (workspace.isDirty(file)) {
      error = t.unsavedFile;
      return;
    }
    if (addingLib && newLib.trim()) addLib();
    if (libError) return;
    saving = true;
    const settings: Settings = { name: name.trim(), flags: joinFlags(choices), libs, includeDirs };
    try {
      await invoke("write_project_settings", { file, settings });
    } catch (e) {
      error = e === "invalid-name" ? t.invalidName : format(t.saveError, { error: String(e) });
      if (e === "invalid-name") nameInput.focus();
      return;
    } finally {
      saving = false;
    }
    if (project.current && samePath(project.current.file, file)) project.current = { ...project.current, name: settings.name };
    workspace.reloadFromDisk(file);
    languageServer.projectFileSaved(file);
    projectSettings.close();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="{uid}-title" onclose={() => projectSettings.close()}>
  <form onsubmit={save}>
    <div class="content">
      <h2 id="{uid}-title">{t.title} <span class="file">{file.split(/[\\/]/).pop()}</span></h2>
      <div class="columns">
        <div>
          <section>
            <label class="heading" for="{uid}-name">{t.executable}</label>
            <input
              id="{uid}-name"
              name="name"
              bind:this={nameInput}
              bind:value={name}
              spellcheck="false"
              autocomplete="off"
              aria-invalid={error === t.invalidName}
              aria-describedby="{uid}-name-hint"
              oninput={() => (error = "")}
            />
            <p id="{uid}-name-hint" class="hint">{format(t.executableHint, { name: name.trim() || "…" })}</p>
          </section>

          <fieldset>
            <legend class="heading">{t.warnings}</legend>
            {#each WARNING_FLAGS as flag (flag)}
              <label class="check">
                <input
                  type="checkbox"
                  checked={choices.warnings.includes(flag)}
                  onchange={(e) => toggleWarning(flag, e.currentTarget.checked)}
                />
                {warningLabels[flag]} <span class="flag">{flag}</span>
              </label>
            {/each}
          </fieldset>

          {#if showCStandard || !showCppStandard}
            <section>
              <label class="heading" for="{uid}-standard">{t.standard}</label>
              <select id="{uid}-standard" name="standard" bind:value={choices.standard}>
                <option value="">
                  {build.defaultStandards.c ? format(t.standardDefaultIs, { standard: build.defaultStandards.c }) : t.standardDefault}
                </option>
                {#each C_STANDARDS as standard (standard)}
                  <option value={standard}>{standardLabels[standard]}</option>
                {/each}
              </select>
            </section>
          {/if}
          {#if showCppStandard}
            <section>
              <label class="heading" for="{uid}-cpp-standard">{t.cppStandard}</label>
              <select id="{uid}-cpp-standard" name="cpp-standard" bind:value={choices.cppStandard}>
                <option value="">
                  {build.defaultStandards.cpp ? format(t.cppStandardDefaultIs, { standard: build.defaultStandards.cpp }) : t.cppStandardDefault}
                </option>
                {#each CPP_STANDARDS as standard (standard)}
                  <option value={standard}>{standard.toUpperCase()}</option>
                {/each}
              </select>
            </section>
          {/if}

          <label class="check">
            <input type="checkbox" bind:checked={choices.debug} />
            {t.debug} <span class="flag">-g</span>
          </label>
        </div>

        <div>
          <section>
            <h3 class="heading" id="{uid}-dirs">{t.includeDirs}</h3>
            <ul class="list" aria-labelledby="{uid}-dirs">
              {#each includeDirs as dir (dir)}
                <li class="item">
                  <span class="mono">{dir}</span>
                  <button
                    type="button"
                    class="remove"
                    aria-label={format(t.remove, { name: dir })}
                    onclick={() => (includeDirs = includeDirs.filter((d) => d !== dir))}
                  >
                    <X size={14} aria-hidden="true" />
                  </button>
                </li>
              {/each}
              <li><button type="button" class="add" onclick={addFolder}><Plus size={14} aria-hidden="true" />{t.addFolder}</button></li>
            </ul>
            <p class="hint" class:error={!!folderError} aria-live="polite">{folderError || t.includeDirsHint}</p>
          </section>

          <section>
            <h3 class="heading" id="{uid}-libs">{t.libs}</h3>
            <ul class="list" aria-labelledby="{uid}-libs">
              {#each libs as lib (lib)}
                <li class="item">
                  <span><span class="mono">{lib}</span>{#if libLabels[lib]}<span class="muted lib-label">{libLabels[lib]}</span>{/if}</span>
                  <button
                    type="button"
                    class="remove"
                    aria-label={format(t.remove, { name: lib })}
                    onclick={() => (libs = libs.filter((l) => l !== lib))}
                  >
                    <X size={14} aria-hidden="true" />
                  </button>
                </li>
              {/each}
              <li>
                {#if addingLib}
                  <input
                    bind:this={libInput}
                    bind:value={newLib}
                    class="lib-input"
                    name="new-lib"
                    aria-label={t.libName}
                    aria-invalid={!!libError}
                    placeholder="pthread"
                    spellcheck="false"
                    autocomplete="off"
                    onkeydown={onLibKey}
                    oninput={() => (libError = "")}
                    onblur={() => !libError && addLib()}
                  />
                {:else}
                  <button type="button" class="add" onclick={startAddingLib}><Plus size={14} aria-hidden="true" />{t.addLib}</button>
                {/if}
              </li>
            </ul>
            {#if libError}<p class="hint error" aria-live="polite">{libError}</p>{/if}
          </section>

          <section>
            <label class="heading" for="{uid}-other">{t.other}</label>
            <input id="{uid}-other" name="other" class="mono" bind:value={choices.other} spellcheck="false" autocomplete="off" placeholder="-O2" />
          </section>
        </div>
      </div>
      {#if error}<p class="hint error" role="alert">{error}</p>{/if}
    </div>

    <footer>
      <button type="button" class="link" onclick={editAsText}>{t.editAsText}</button>
      <div class="actions">
        <button type="button" class="secondary" onclick={() => projectSettings.close()}>{i18n.t.dialogs.cancel}</button>
        <button type="submit" class="primary" disabled={saving}>{saving ? t.saving : t.save}</button>
      </div>
    </footer>
  </form>
</dialog>

<style>
  dialog {
    width: min(680px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 0;
    overscroll-behavior: contain;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.45);
  }

  form {
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - 34px);
  }

  .content {
    min-height: 0;
    padding: 18px 22px 4px;
    overflow-y: auto;
  }

  h2 {
    margin: 0 0 16px;
    font-size: 16px;
    font-weight: 600;
  }

  .file {
    margin-left: 6px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    font-weight: 400;
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 0 28px;
  }

  section,
  fieldset {
    margin: 0 0 18px;
    padding: 0;
    border: none;
  }

  .heading {
    display: block;
    margin: 0 0 8px;
    padding: 0;
    font-size: inherit;
    font-weight: 600;
  }

  input:not([type="checkbox"]),
  select {
    width: 100%;
    padding: 6px 10px;
    color: var(--text);
    font: inherit;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  input[aria-invalid="true"] {
    border-color: var(--error);
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 0;
    cursor: pointer;
  }

  .check input {
    margin: 0;
    accent-color: var(--text);
  }

  .flag,
  .mono {
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }

  .flag,
  .muted {
    color: var(--text-muted);
  }

  .lib-label {
    margin-left: 8px;
  }

  .hint {
    margin: 6px 0 0;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .hint.error {
    color: var(--error);
  }

  .list {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    overflow: hidden;
  }

  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 4px 4px 10px;
    border-bottom: 1px solid var(--border);
  }

  .item > span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .remove {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .remove:hover {
    color: var(--text);
    background: var(--hover);
  }

  .add {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 6px 10px;
    color: var(--text-muted);
    text-align: left;
  }

  .add:hover {
    color: var(--text);
    background: var(--hover);
  }

  .list .lib-input {
    border: none;
    border-radius: 0;
    background: transparent;
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 22px;
    border-top: 1px solid var(--border);
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .link {
    color: var(--text-muted);
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .link:hover {
    color: var(--text);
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
