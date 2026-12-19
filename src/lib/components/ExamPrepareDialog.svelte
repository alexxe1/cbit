<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { pickFolder } from "$lib/fileDialogs";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.examTools);
  const open = $derived(examTools.mode === "prepare");

  let projectDir = $state("");
  let title = $state("");
  let start = $state("");
  let end = $state("");
  let idLabel = $state("");
  let deliveryNote = $state("");
  let watchdog = $state<"close" | "simulate">("close");
  let creating = $state(false);
  let error = $state<string | null>(null);
  let created = $state.raw<{ path: string; passphrase: string } | null>(null);

  $effect(() => {
    if (open && !dialog.open) {
      created = null;
      error = null;
      idLabel ||= i18n.t.exam.defaultIdLabel;
      if (!start) suggestTimes();
      dialog.showModal();
    } else if (!open && dialog.open) dialog.close();
  });

  async function chooseFolder() {
    const folder = await pickFolder(projectDir || undefined);
    if (folder) projectDir = folder;
  }

  /**
   * Typing a date into WebKitGTK's datetime field is clumsy: start from the next half hour and a
   * two-hour exam, so the teacher only adjusts.
   */
  function suggestTimes() {
    const from = new Date();
    from.setSeconds(0, 0);
    from.setMinutes(from.getMinutes() < 30 ? 30 : 60);
    start = toInput(from);
    end = toInput(new Date(from.getTime() + 2 * 60 * 60 * 1000));
  }

  function toInput(date: Date) {
    const two = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}T${two(date.getHours())}:${two(date.getMinutes())}`;
  }

  /** The date input gives "2027-04-20T19:00"; the exam file uses a space. */
  const fromInput = (value: string) => value.replace("T", " ");

  async function create(event: SubmitEvent) {
    event.preventDefault();
    if (!projectDir || !title.trim() || !start || !end) {
      error = examErrorText("exam-details");
      return;
    }
    if (end <= start) {
      error = t.endBeforeStart;
      return;
    }
    creating = true;
    error = null;
    try {
      created = await invoke("exam_create", {
        exam: { projectDir, title, start: fromInput(start), end: fromInput(end), idLabel, deliveryNote, watchdog },
      });
    } catch (reason) {
      error = examErrorText(reason);
    }
    creating = false;
  }
</script>

<dialog bind:this={dialog} aria-labelledby="exam-prepare-title" onclose={() => examTools.close()}>
  {#if created}
    <h2 id="exam-prepare-title">{t.passphraseTitle}</h2>
    <p class="label">{t.savedAt}</p>
    <p class="mono path">{created.path}</p>
    <p class="label">{t.passphrase}</p>
    <p class="passphrase">{created.passphrase}</p>
    <p class="note warning">{t.passphraseKeep}</p>
    <p class="note">{t.passphraseWhen}</p>
    <p class="muted">{t.nextSteps}</p>
    <div class="actions">
      <button class="primary" onclick={() => examTools.close()}>{t.done}</button>
    </div>
  {:else}
    <form onsubmit={create}>
      <h2 id="exam-prepare-title">{t.prepareTitle}</h2>
      <div class="field">
        <span class="label">{t.projectFolder}</span>
        <div class="row">
          <span class="mono path" class:muted={!projectDir}>{projectDir || t.noFolder}</span>
          <button type="button" class="secondary" onclick={chooseFolder}>{t.chooseFolder}</button>
        </div>
      </div>
      <label class="field">{t.title}<input bind:value={title} placeholder={t.titlePlaceholder} /></label>
      <div class="pair">
        <label class="field">{t.start}<input type="datetime-local" bind:value={start} /></label>
        <label class="field">{t.end}<input type="datetime-local" bind:value={end} /></label>
      </div>
      <label class="field">{t.idLabel}<input bind:value={idLabel} /></label>
      <label class="field">{t.deliveryNote}<input bind:value={deliveryNote} placeholder={t.deliveryPlaceholder} /></label>
      <label class="field">
        {t.watchdog}
        <select bind:value={watchdog}>
          <option value="close">{t.watchdogClose}</option>
          <option value="simulate">{t.watchdogSimulate}</option>
        </select>
      </label>
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <div class="actions">
        <button type="button" class="secondary" onclick={() => examTools.close()}>{i18n.t.dialogs.cancel}</button>
        <button type="submit" class="primary" disabled={creating}>{creating ? t.creating : t.create}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 32px));
    padding: 20px 22px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
    user-select: text;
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
    margin: 0 0 4px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .row .path {
    flex: 1;
    min-width: 0;
    font-size: var(--text-base);
    color: var(--text);
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  input,
  select {
    display: block;
    width: 100%;
    margin-top: 4px;
    padding: 6px 9px;
    font: inherit;
    font-size: var(--text-base);
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    color-scheme: inherit;
  }

  input:focus-visible,
  select:focus-visible,
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .path {
    margin: 0 0 12px;
    overflow-wrap: anywhere;
  }

  .row .path.muted,
  .muted {
    color: var(--text-muted);
    font-family: var(--font);
  }

  .passphrase {
    margin: 0 0 14px;
    font-family: var(--font-mono);
    font-size: 24px;
    letter-spacing: 2px;
    color: var(--yellow);
  }

  .note {
    margin: 0 0 10px;
    padding-left: 10px;
    border-left: 3px solid var(--info);
  }

  .note.warning {
    border-color: var(--warning);
  }

  .error {
    margin: 0 0 10px;
    color: var(--error);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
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
