<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { pickFolder } from "$lib/fileDialogs";
  import { project } from "$lib/project/project.svelte";
  import DatePicker from "./DatePicker.svelte";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.examTools);
  const open = $derived(examTools.mode === "prepare");


  let projectDir = $state("");
  let title = $state("");
  /** "2027-04-20" */
  let day = $state("");
  /** As typed: "19:00", "19" or "1900". */
  let startTime = $state("");
  let endTime = $state("");
  let idLabel = $state("");
  let deliveryNote = $state("");
  let showCode = $state(true);
  let watchdog = $state<"close" | "simulate">("close");
  let creating = $state(false);
  let error = $state<string | null>(null);
  let created = $state.raw<{ path: string; passphrase: string } | null>(null);
  let copied = $state(false);

  async function copyPassphrase() {
    if (!created) return;
    await navigator.clipboard.writeText(created.passphrase);
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }

  const two = (n: number) => String(n).padStart(2, "0");
  const dayText = (date: Date) => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  const timeText = (date: Date) => `${two(date.getHours())}:${two(date.getMinutes())}`;

  /** "19", "1900", "9:30" -> "19:00", "19:00", "09:30"; null if it isn't a time. */
  function readTime(text: string): string | null {
    const digits = text.replace(/\D/g, "");
    const parts = text.includes(":") ? text.split(":").map((p) => p.replace(/\D/g, "")) : null;
    const [h, m] = parts
      ? [Number(parts[0]), Number(parts[1] || 0)]
      : digits.length <= 2
        ? [Number(digits), 0]
        : [Number(digits.slice(0, -2)), Number(digits.slice(-2))];
    if (!digits || h > 23 || m > 59) return null;
    return `${two(h)}:${two(m)}`;
  }

  const start = $derived(readTime(startTime));
  const end = $derived(readTime(endTime));
  /** An exam past midnight ends the next day. */
  const nextDay = $derived(!!start && !!end && end <= start);

  function stamps() {
    const [y, m, d] = day.split("-").map(Number);
    const endDay = new Date(y, m - 1, d + (nextDay ? 1 : 0));
    return { start: `${day} ${start}`, end: `${dayText(endDay)} ${end}` };
  }

  /** From the next half hour: a teacher usually only moves the day. */
  function suggestStart() {
    const from = new Date();
    from.setSeconds(0, 0);
    from.setMinutes(from.getMinutes() < 30 ? 30 : 60);
    day = dayText(from);
    startTime = timeText(from);
    endTime = timeText(new Date(from.getTime() + 2 * 60 * 60 * 1000));
  }

  $effect(() => {
    if (open && !dialog.open) {
      created = null;
      error = null;
      idLabel ||= i18n.t.exam.defaultIdLabel;
      projectDir ||= project.current?.root ?? "";
      if (!day) suggestStart();
      dialog.showModal();
    } else if (!open && dialog.open) dialog.close();
  });

  async function chooseFolder() {
    const folder = await pickFolder(projectDir || project.current?.root || undefined);
    if (folder) projectDir = folder;
  }

  async function create(event: SubmitEvent) {
    event.preventDefault();
    if (!projectDir || !title.trim() || !start || !end) {
      error = examErrorText("exam-details");
      return;
    }
    creating = true;
    error = null;
    try {
      created = await invoke("exam_create", {
        exam: {
          projectDir,
          title,
          ...stamps(),
          idLabel,
          deliveryNote,
          showCode,
          watchdog,
          language: i18n.code,
        },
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
    <div class="row">
      <p class="mono path">{created.path}</p>
      <button class="secondary" onclick={() => created && revealItemInDir(created.path)}>{t.reveal}</button>
    </div>
    <div class="row label-row">
      <p class="label">{t.passphrase}</p>
      <button class="secondary" onclick={copyPassphrase}>{copied ? i18n.t.panel.copied : i18n.t.panel.copy}</button>
    </div>
    <p class="passphrase">{created.passphrase}</p>
    <p class="note warning">{t.passphraseKeep}</p>
    <p class="note">{t.passphraseWhen}</p>
    <p class="muted">{t.nextSteps}</p>
    <p class="note danger">{t.tryOnCopy}</p>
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
          {#if project.current && project.current.root !== projectDir}
            <button type="button" class="secondary" onclick={() => (projectDir = project.current!.root)}>
              {t.openProject}
            </button>
          {/if}
          <button type="button" class="secondary" onclick={chooseFolder}>{t.chooseFolder}</button>
        </div>
      </div>
      <label class="field">{t.title}<input bind:value={title} placeholder={t.titlePlaceholder} /></label>
      <DatePicker bind:value={day} label={t.day} />
      <div class="pair">
        <label class="field">
          {t.start}
          <input
            bind:value={startTime}
            onblur={() => (startTime = start ?? startTime)}
            class:invalid={startTime && !start}
            inputmode="numeric"
            placeholder="19:00"
            autocomplete="off"
          />
        </label>
        <label class="field">
          {t.end}
          <input
            bind:value={endTime}
            onblur={() => (endTime = end ?? endTime)}
            class:invalid={endTime && !end}
            inputmode="numeric"
            placeholder="21:00"
            autocomplete="off"
          />
        </label>
      </div>
      {#if nextDay}<p class="ends">{t.endsNextDay}</p>{/if}
      <label class="field">{t.idLabel}<input bind:value={idLabel} /></label>
      <label class="field">{t.deliveryNote}<input bind:value={deliveryNote} placeholder={t.deliveryPlaceholder} /></label>
      <label class="check">
        <input type="checkbox" bind:checked={showCode} />
        <span>{t.showCode}<span class="hint">{t.showCodeHint}</span></span>
      </label>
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

  input.invalid {
    border-color: var(--error);
  }

  .ends {
    margin: -4px 0 12px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-bottom: 12px;
    font-size: var(--text-base);
    cursor: pointer;
  }

  .check input {
    width: auto;
    margin: 3px 0 0;
    accent-color: var(--text);
  }

  .check .hint {
    display: block;
    color: var(--text-muted);
    font-size: var(--text-sm);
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

  .label-row {
    justify-content: space-between;
    margin-bottom: 4px;
  }

  .label-row .label {
    margin: 0;
  }

  .passphrase {
    margin: 0 0 14px;
    font-size: 18px;
    white-space: nowrap;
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

  .note.danger {
    color: var(--error);
    border-color: var(--error);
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
