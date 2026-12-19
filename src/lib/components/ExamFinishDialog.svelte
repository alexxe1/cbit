<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { clock, exam, examErrorText } from "$lib/exam/exam.svelte";
  import { project, type Entry } from "$lib/project/project.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.exam);
  const open = $derived(exam.finishing || !!exam.finished);

  let id = $state("");
  let lastName = $state("");
  let firstName = $state("");
  let sending = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });

  function fileNames(entries: Entry[]): string[] {
    return entries.flatMap((e) => (e.isDir ? fileNames(e.children) : [e.name]));
  }

  const files = $derived(fileNames(project.tree).join(", "));
  const unsaved = $derived(
    workspace.documents
      .filter((d) => d.dirty && d.path && project.contains(d.path))
      .map((d) => d.name)
      .join(", "),
  );
  const timeOf = (date: Date) => date.toLocaleTimeString(i18n.code, { hour: "2-digit", minute: "2-digit" });

  async function handIn(event: SubmitEvent) {
    event.preventDefault();
    if (!id.trim() || !lastName.trim() || !firstName.trim()) {
      error = examErrorText("exam-details");
      return;
    }
    sending = true;
    const result = await exam.finish(id, lastName, firstName);
    sending = false;
    error = result && examErrorText(result);
  }

  /** The dialog only goes away by choice: Escape would otherwise close it mid-delivery. */
  function onCancel(event: Event) {
    event.preventDefault();
    if (!exam.finished && !sending) exam.finishing = false;
  }
</script>

<dialog bind:this={dialog} aria-labelledby="exam-finish-title" oncancel={onCancel}>
  {#if exam.finished}
    <h2 id="exam-finish-title">{t.doneTitle}</h2>
    <p class="label">{t.zipAt}</p>
    <p class="mono value">{exam.finished.zip}</p>
    {#if exam.info?.showCode}
      <p class="label">{t.code}</p>
      <p class="code">{exam.finished.code}</p>
    {/if}
    <p class="muted">{format(t.doneNote, { time: clock(exam.finished.finished) })}</p>
    <p class="note">{exam.info?.deliveryNote || t.defaultDelivery}</p>
    <div class="actions">
      <button class="secondary" onclick={() => exam.close()}>{t.closeCbit}</button>
    </div>
  {:else}
    <form onsubmit={handIn}>
      <h2 id="exam-finish-title">{t.finishTitle}</h2>
      <p class="muted">{t.finishExplain}</p>
      <label>
        {exam.info?.idLabel || t.defaultIdLabel}
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={id} autofocus autocomplete="off" spellcheck="false" />
      </label>
      <div class="names">
        <label>{t.lastName}<input bind:value={lastName} autocomplete="off" /></label>
        <label>{t.firstName}<input bind:value={firstName} autocomplete="off" /></label>
      </div>
      <dl class="summary">
        <div><dt>{t.files}</dt><dd>{files}</dd></div>
        <div>
          <dt>{t.lastBuild}</dt>
          {#if exam.lastBuild}
            <dd class:ok={exam.lastBuild.ok} class:failed={!exam.lastBuild.ok}>
              {format(exam.lastBuild.ok ? t.lastBuildOk : t.lastBuildFailed, { time: timeOf(exam.lastBuild.time) })}
            </dd>
          {:else}
            <dd>{t.noBuild}</dd>
          {/if}
        </div>
        {#if unsaved}
          <div><dt>{t.unsaved}</dt><dd class="pending">{format(t.unsavedNote, { names: unsaved })}</dd></div>
        {/if}
      </dl>
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <div class="actions">
        <button type="button" class="secondary" disabled={sending} onclick={() => (exam.finishing = false)}>
          {t.keepGoing}
        </button>
        <button type="submit" class="run" disabled={sending}>{sending ? t.handingIn : t.handIn}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 32px));
    padding: 20px 22px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
    user-select: text;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
  }

  h2 {
    margin: 0 0 4px;
    font-size: 17px;
    font-weight: 600;
  }

  .muted {
    margin: 0 0 16px;
    color: var(--text-muted);
  }

  label {
    display: block;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  input {
    display: block;
    width: 100%;
    margin-top: 4px;
    padding: 7px 10px;
    font: inherit;
    font-size: var(--text-base);
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  input:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 0;
  }

  .names {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    margin: 10px 0 16px;
  }

  .summary {
    margin: 0 0 16px;
    padding: 8px 12px;
    background: var(--bg);
    border-radius: var(--radius-panel);
  }

  .summary div {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 4px 0;
  }

  dt {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  dd {
    margin: 0;
    text-align: right;
    overflow-wrap: anywhere;
  }

  .ok {
    color: var(--success);
  }

  .failed,
  .error {
    color: var(--error);
  }

  .pending {
    color: var(--warning);
  }

  .error {
    margin: 0 0 12px;
  }

  .label {
    margin: 10px 0 2px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .value {
    margin: 0 0 4px;
    overflow-wrap: anywhere;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .code {
    margin: 0 0 4px;
    font-family: var(--font-mono);
    font-size: 26px;
    letter-spacing: 2px;
    color: var(--yellow);
  }

  .note {
    margin: 0 0 18px;
    padding-left: 10px;
    border-left: 3px solid var(--info);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }

  .actions button {
    padding: 8px 16px;
    border-radius: var(--radius-control);
  }

  .secondary {
    border: 1px solid var(--border);
  }

  .secondary:hover {
    background: var(--hover);
  }

  .run {
    font-weight: 600;
    color: var(--on-run);
    background: var(--run);
  }

  button:disabled {
    opacity: 0.5;
  }

  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
