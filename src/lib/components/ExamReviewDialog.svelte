<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { grading } from "$lib/exam/grading.svelte";
  import { pickFiles, pickFolder } from "$lib/fileDialogs";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.examTools);
  const open = $derived(examTools.mode === "review");

  let original = $state("");
  let paths = $state<string[]>([]);
  let passphrase = $state("");
  let folder = $state("");
  let checking = $state(false);
  let error = $state<string | null>(null);

  // Each time empty: the passphrase mustn't stay on a shared computer.
  $effect(() => {
    if (open && !dialog.open) {
      original = passphrase = folder = "";
      paths = [];
      error = null;
      dialog.showModal();
    }
    else if (!open && dialog.open) dialog.close();
  });

  const baseName = (path: string) => path.split(/[\\/]/).pop() ?? path;
  const parent = (path: string) => path.replace(/[\\/][^\\/]*$/, "");

  async function chooseExam() {
    const [path] = await pickFiles({ filters: [{ name: t.examFiles, extensions: ["cbitexam"] }] });
    if (path) original = path;
  }

  async function chooseZips() {
    const chosen = await pickFiles({ multiple: true, filters: [{ name: t.zipFiles, extensions: ["zip"] }] });
    if (chosen.length) paths = chosen;
  }

  async function chooseZipFolder() {
    const chosen = await pickFolder();
    if (chosen) paths = [chosen];
  }

  async function chooseFolder() {
    const chosen = await pickFolder(paths[0] ? parent(paths[0]) : undefined, { title: t.gradingFolderTitle });
    if (chosen) folder = chosen;
  }

  /** Unpacks every delivery into the folder and goes through them beside the code. */
  async function start(event: SubmitEvent) {
    event.preventDefault();
    if (!original || !paths.length || !passphrase.trim() || !folder) {
      error = examErrorText("exam-details");
      return;
    }
    checking = true;
    error = null;
    const result = await grading.create(original, paths, passphrase, folder);
    checking = false;
    if (result) error = examErrorText(result);
    else examTools.close();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="exam-review-title" onclose={() => examTools.close()}>
  <h2 id="exam-review-title">{t.reviewTitle}</h2>

  <form onsubmit={start}>
    <div class="field">
      <span class="label">{t.original}</span>
      <div class="row">
        <button type="button" class="secondary" onclick={chooseExam}>{t.chooseExam}</button>
        {#if original}<span class="mono path">{baseName(original)}</span>{/if}
      </div>
    </div>
    <div class="field">
      <span class="label">{t.deliveries}</span>
      <div class="row">
        <button type="button" class="secondary" onclick={chooseZips}>{t.chooseZips}</button>
        <button type="button" class="secondary" onclick={chooseZipFolder}>{t.chooseZipFolder}</button>
        {#if paths.length}
          <span class="mono path">
            {paths.length === 1 ? baseName(paths[0]) : format(t.deliveriesCount, { count: paths.length })}
          </span>
        {/if}
      </div>
    </div>
    <label class="field">
      {t.passphraseInput}
      <input bind:value={passphrase} class="mono" autocomplete="off" spellcheck="false" placeholder={t.passphrasePlaceholder} />
    </label>
    <div class="field">
      <span class="label">{t.gradingFolderTitle}</span>
      <div class="row">
        <button type="button" class="secondary" onclick={chooseFolder}>{t.chooseFolder}</button>
        {#if folder}<span class="mono path">{folder}</span>{/if}
      </div>
    </div>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="actions">
      <button type="button" class="secondary" onclick={() => examTools.close()}>{i18n.t.dialogs.cancel}</button>
      <button type="submit" class="primary" disabled={checking}>{checking ? t.checking : t.check}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    padding: 20px 22px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
    user-select: text;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.45);
  }

  h2 {
    margin: 0 0 14px;
    font-size: 16px;
    font-weight: 600;
  }

  .field {
    display: block;
    margin-bottom: 12px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .label {
    display: block;
    margin-bottom: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .row .path {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--text);
    font-size: var(--text-base);
  }

  input {
    display: block;
    width: 100%;
    margin-top: 4px;
    padding: 6px 9px;
    font-size: var(--text-base);
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  input:focus-visible,
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .error {
    margin: 0 0 10px;
    color: var(--error);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }

  .actions button,
  .row button {
    padding: 6px 14px;
    border-radius: var(--radius-control);
    flex-shrink: 0;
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
  }
</style>
