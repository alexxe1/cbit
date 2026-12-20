<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { examTools } from "$lib/exam/examTools.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { clock, parseTime } from "$lib/exam/exam.svelte";
  import { pickFiles, pickFolder } from "$lib/fileDialogs";

  type Entry = { n: number; time: string; kind: string } & Record<string, unknown>;
  type Delivery = {
    file: string;
    exam: "same" | "different" | "missing";
    log: "ok" | "broken" | "missing";
    brokenLines: number;
    files: "same" | "different" | "unknown";
    code: string;
    rezipped: boolean;
    entries: Entry[];
    error: string | null;
  };
  type Review = { title: string; end: string; deliveries: Delivery[] };

  let dialog: HTMLDialogElement;
  const t = $derived(i18n.t.examTools);
  const open = $derived(examTools.mode === "review");

  let original = $state("");
  let paths = $state<string[]>([]);
  let passphrase = $state("");
  let checking = $state(false);
  let error = $state<string | null>(null);
  let review = $state.raw<Review | null>(null);

  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });

  const baseName = (path: string) => path.split(/[\\/]/).pop() ?? path;

  async function chooseExam() {
    const [path] = await pickFiles({ filters: [{ name: t.examFiles, extensions: ["cbitexam"] }] });
    if (path) original = path;
  }

  async function chooseZips() {
    const chosen = await pickFiles({ multiple: true, filters: [{ name: t.zipFiles, extensions: ["zip"] }] });
    if (chosen.length) paths = chosen;
  }

  async function chooseFolder() {
    const folder = await pickFolder();
    if (folder) paths = [folder];
  }

  async function check(event: SubmitEvent) {
    event.preventDefault();
    if (!original || !paths.length || !passphrase.trim()) {
      error = examErrorText("exam-details");
      return;
    }
    checking = true;
    error = null;
    try {
      review = await invoke<Review>("exam_review", { original, paths, passphrase });
    } catch (reason) {
      error = examErrorText(reason);
    }
    checking = false;
  }

  /**
   * The same exam folder may have been used by an earlier student on that computer: what counts
   * is the last attempt, from the last fresh start.
   */
  function attempt(d: Delivery): Entry[] {
    const index = d.entries.findLastIndex((e) => e.kind === "started" && !e.resumed);
    return index < 0 ? d.entries : d.entries.slice(index);
  }

  function finishedEntry(d: Delivery) {
    return d.entries.findLast((e) => e.kind === "finished");
  }

  function student(d: Delivery) {
    const f = finishedEntry(d);
    return f ? `${f.last_name}, ${f.first_name} (${f.id})` : t.unknownStudent;
  }

  function startedAt(d: Delivery) {
    return attempt(d)[0]?.kind === "started" ? attempt(d)[0].time : null;
  }

  /** "40123456_Perez_Juan.zip" against what was typed when finishing. */
  function nameMismatch(d: Delivery) {
    const f = finishedEntry(d);
    if (!f) return false;
    const simple = (text: string) => text.normalize("NFD").replace(/[^a-zA-Z0-9]/g, "").toLowerCase();
    return simple(d.file.replace(/\.zip$/i, "")) !== simple(`${f.id}${f.last_name}${f.first_name}`);
  }

  /** Whole minutes past the end time when it was finished, or 0. */
  function minutesLate(d: Delivery) {
    const f = finishedEntry(d);
    if (!f || !review) return 0;
    return Math.max(0, Math.ceil((parseTime(f.time).getTime() - parseTime(review.end).getTime()) / 60000));
  }

  /** Everything worth a look, shown without opening the delivery. */
  function alerts(d: Delivery): string[] {
    const list: string[] = [];
    if (d.error) list.push(format(t.reviewError, { error: d.error }));
    if (d.rezipped) list.push(t.alertRezipped);
    if (d.log === "missing") list.push(t.alertNoLog);
    if (d.exam === "missing") list.push(t.alertNoExam);
    list.push(...attempt(d).flatMap(warnings));
    const late = minutesLate(d);
    if (late) list.push(format(t.alertLate, { minutes: late }));
    if (nameMismatch(d)) list.push(t.nameMismatch);
    return list;
  }

  const count = (d: Delivery, kind: string) => attempt(d).filter((e) => e.kind === kind).length;

  function describe(e: Entry): string {
    const name = String(e.title || e.program || "");
    switch (e.kind) {
      case "started":
        return e.resumed ? t.eventResumed : t.eventStarted;
      case "quit":
        return t.eventQuit;
      case "closed":
        return format(e.forced ? t.eventForced : t.eventClosed, { name });
      case "would_close":
        return format(t.eventWouldClose, { name });
      case "build":
        return e.ok ? t.eventBuildOk : t.eventBuildFailed;
      case "finished":
        return format(t.eventFinished, { name: `${e.last_name}, ${e.first_name}`, id: String(e.id), code: String(e.code) });
      default:
        return e.kind;
    }
  }

  /** Warnings that go under the event, in their own line. */
  function warnings(e: Entry): string[] {
    if (e.kind !== "started") return [];
    const list: string[] = [];
    const changed = e.changed as string[];
    if (changed?.length) list.push(format(t.eventChanged, { names: changed.join(", ") }));
    if (e.late && review) list.push(format(t.eventLate, { time: clock(review.end) }));
    if (e.finished_before) list.push(format(t.eventFinishedBefore, { time: clock(String(e.finished_before)) }));
    return list;
  }

  const mark = (ok: boolean) => (ok ? "✔" : "✘");
</script>

<dialog bind:this={dialog} class:wide={review} aria-labelledby="exam-review-title" onclose={() => examTools.close()}>
  <h2 id="exam-review-title">{review ? review.title : t.reviewTitle}</h2>

  {#if !review}
    <form onsubmit={check}>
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
          <button type="button" class="secondary" onclick={chooseFolder}>{t.chooseZipFolder}</button>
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
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <div class="actions">
        <button type="button" class="secondary" onclick={() => examTools.close()}>{i18n.t.dialogs.cancel}</button>
        <button type="submit" class="primary" disabled={checking}>{checking ? t.checking : t.check}</button>
      </div>
    </form>
  {:else}
    <div class="list">
      {#each review.deliveries as d (d.file)}
        {@const finished = finishedEntry(d)}
        {@const started = startedAt(d)}
        <details>
          <summary>
            <span class="who">{student(d)}</span>
            <span class="mono file">{d.file}</span>
            <span class="checks">
              <span class:bad={d.exam !== "same"}>{mark(d.exam === "same")} {t.examFile}</span>
              <span class:bad={d.log !== "ok"}>
                {mark(d.log === "ok")} {t.log}{d.log === "broken" ? `: ${format(t.logBroken, { count: d.brokenLines })}` : d.log === "missing" ? `: ${t.missing}` : ""}
              </span>
              <span class:bad={d.files !== "same"}>
                {mark(d.files === "same")} {t.files}{d.files === "different" ? `: ${t.different}` : d.files === "unknown" ? `: ${t.unknown}` : ""}
              </span>
              <span class="mono">{t.code} {d.code}</span>
            </span>
            <span class="facts">
              {[
                started ? format(t.started, { time: clock(started) }) : "",
                finished ? format(t.finished, { time: clock(finished.time) }) : t.notFinished,
                format(t.closedCount, { count: count(d, "closed") + count(d, "would_close") }),
                format(t.buildCount, { count: count(d, "build") }),
              ]
                .filter(Boolean)
                .join(", ")}
            </span>
            {#each alerts(d) as alert}<span class="bad">{alert}</span>{/each}
          </summary>
          {#if !d.entries.length}<p class="empty">{t.noEvents}</p>{/if}
          <ol class="events" aria-label={t.events}>
            {#each d.entries as e (e.n)}
              <li class:earlier={!attempt(d).includes(e)}>
                <span class="mono time">{clock(e.time)}</span>
                <span>{describe(e)}</span>
                {#each warnings(e) as warning}<span class="bad warning">{warning}</span>{/each}
                {#if e.kind === "build"}
                  <details class="code">
                    <summary>{t.viewCode}</summary>
                    {#each Object.entries(e.files as Record<string, string>) as [name, text] (name)}
                      <p class="mono name">{name}</p>
                      <pre>{text}</pre>
                    {/each}
                  </details>
                {/if}
              </li>
            {/each}
          </ol>
        </details>
      {/each}
    </div>
    <div class="actions">
      <button class="secondary" onclick={() => (review = null)}>{t.reviewOther}</button>
      <button class="primary" onclick={() => examTools.close()}>{t.done}</button>
    </div>
  {/if}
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

  dialog.wide {
    width: min(760px, calc(100vw - 32px));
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
  button:focus-visible,
  summary:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .list {
    overflow-y: auto;
    min-height: 0;
  }

  .list > details {
    border-top: 1px solid var(--border);
    padding: 10px 0;
  }

  .list > details > summary {
    display: grid;
    gap: 3px;
    cursor: pointer;
    list-style: none;
  }

  .who {
    font-weight: 600;
  }

  .file,
  .facts {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    color: var(--success);
  }

  .checks .mono {
    color: var(--text);
  }

  .bad {
    color: var(--error);
  }

  .empty {
    margin: 8px 0 0;
    color: var(--text-muted);
  }

  .events {
    margin: 8px 0 0;
    padding-left: 0;
    list-style: none;
  }

  .events li {
    display: grid;
    grid-template-columns: 52px 1fr;
    column-gap: 8px;
    padding: 2px 0;
  }

  .events li > :not(.time) {
    grid-column: 2;
  }

  .time {
    color: var(--text-muted);
  }

  /* Before this student's attempt: an earlier student on the same computer. */
  .earlier {
    opacity: 0.55;
  }

  .code summary {
    color: var(--info);
    cursor: pointer;
  }

  .name {
    margin: 6px 0 2px;
    color: var(--text-muted);
  }

  pre {
    margin: 0;
    padding: 8px;
    max-height: 260px;
    overflow: auto;
    font-family: var(--font-mono);
    font-size: 12px;
    background: var(--bg);
    border-radius: var(--radius-control);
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
