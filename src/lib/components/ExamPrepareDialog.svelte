<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { pickFolder } from "$lib/fileDialogs";
  import { project } from "$lib/project/project.svelte";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.examTools);
  const open = $derived(examTools.mode === "prepare");

  const DAYS_AHEAD = 120;
  const DURATIONS = [30, 45, 60, 90, 120, 150, 180, 240, 300];

  let projectDir = $state("");
  let title = $state("");
  /** "2027-04-20" */
  let day = $state("");
  /** "19:00" */
  let time = $state("");
  let minutes = $state(120);
  let idLabel = $state("");
  let deliveryNote = $state("");
  let showCode = $state(true);
  let watchdog = $state<"close" | "simulate">("close");
  let creating = $state(false);
  let error = $state<string | null>(null);
  let created = $state.raw<{ path: string; passphrase: string } | null>(null);

  const two = (n: number) => String(n).padStart(2, "0");
  const dayText = (date: Date) => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  const timeText = (date: Date) => `${two(date.getHours())}:${two(date.getMinutes())}`;

  function startDate() {
    const [y, m, d] = day.split("-").map(Number);
    const [h, min] = time.split(":").map(Number);
    return new Date(y, m - 1, d, h, min);
  }
  const endDate = $derived(day && time ? new Date(startDate().getTime() + minutes * 60_000) : null);

  const days = $derived.by(() => {
    const formatter = new Intl.DateTimeFormat(i18n.code, { weekday: "long", day: "numeric", month: "long" });
    const today = new Date();
    return Array.from({ length: DAYS_AHEAD }, (_, i) => {
      const date = new Date(today.getFullYear(), today.getMonth(), today.getDate() + i);
      return { value: dayText(date), label: formatter.format(date) };
    });
  });
  const times = Array.from({ length: 96 }, (_, i) => `${two(Math.floor(i / 4))}:${two((i % 4) * 15)}`);

  function durationText(total: number) {
    const [h, m] = [Math.floor(total / 60), total % 60];
    if (!h) return format(t.durationMinutes, { m });
    return m ? format(t.durationHoursMinutes, { h, m }) : format(t.durationHours, { h });
  }

  /** From the next half hour: a teacher usually only moves the day. */
  function suggestStart() {
    const from = new Date();
    from.setSeconds(0, 0);
    from.setMinutes(from.getMinutes() < 30 ? 30 : 60);
    day = dayText(from);
    time = timeText(from);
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
    if (!projectDir || !title.trim() || !endDate) {
      error = examErrorText("exam-details");
      return;
    }
    creating = true;
    error = null;
    const stamp = (date: Date) => `${dayText(date)} ${timeText(date)}`;
    try {
      created = await invoke("exam_create", {
        exam: {
          projectDir,
          title,
          start: stamp(startDate()),
          end: stamp(endDate),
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
          {#if project.current && project.current.root !== projectDir}
            <button type="button" class="secondary" onclick={() => (projectDir = project.current!.root)}>
              {t.openProject}
            </button>
          {/if}
          <button type="button" class="secondary" onclick={chooseFolder}>{t.chooseFolder}</button>
        </div>
      </div>
      <label class="field">{t.title}<input bind:value={title} placeholder={t.titlePlaceholder} /></label>
      <label class="field">
        {t.day}
        <select bind:value={day}>
          {#each days as option (option.value)}<option value={option.value}>{option.label}</option>{/each}
        </select>
      </label>
      <div class="pair">
        <label class="field">
          {t.start}
          <select bind:value={time}>
            {#each times as option (option)}<option value={option}>{option}</option>{/each}
          </select>
        </label>
        <label class="field">
          {t.duration}
          <select bind:value={minutes}>
            {#each DURATIONS as option (option)}<option value={option}>{durationText(option)}</option>{/each}
          </select>
        </label>
      </div>
      {#if endDate}
        <p class="ends">
          {format(endDate.toDateString() === startDate().toDateString() ? t.endsAt : t.endsNextDay, {
            time: timeText(endDate),
          })}
        </p>
      {/if}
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
