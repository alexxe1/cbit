<script lang="ts">
  import { Check, ChevronLeft, ChevronRight, X } from "@lucide/svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { grading } from "$lib/exam/grading.svelte";
  import { hasProblems, studentName } from "$lib/exam/review";
  import { notice } from "$lib/notice.svelte";
  import DeliveryReport from "./DeliveryReport.svelte";

  const t = $derived(i18n.t.examTools);
  const view = $derived(grading.view);
  const student = $derived(view?.students[grading.current]);
  const done = $derived(grading.counted.filter((s) => s.mark.done).length);

  async function exportCsv() {
    const path = await grading.exportCsv();
    if (path) notice.show(format(t.csvSaved, { name: path.split(/[\\/]/).pop() ?? path }));
  }

  function move(by: number) {
    if (!view) return;
    const next = grading.current + by;
    if (next >= 0 && next < view.students.length) grading.select(next);
  }
</script>

{#if view}
  <aside class="panel" aria-label={t.gradingPanel}>
    <header>
      <div class="title">
        <h2>{view.title}</h2>
        <p class="muted">{format(t.gradedCount, { done, total: grading.counted.length })}</p>
      </div>
      <button class="icon" title={t.stopGrading} aria-label={t.stopGrading} onclick={() => grading.close()}>
        <X size={16} />
      </button>
    </header>

    <ol class="students" aria-label={t.students}>
      {#each view.students as s, i (s.folder)}
        <li>
          <button
            class="student"
            class:current={i === grading.current}
            class:ignored={s.mark.ignored}
            title={s.mark.ignored ? t.ignoredHint : undefined}
            onclick={() => grading.select(i)}
          >
            <span class="name">{studentName(s.delivery)}</span>
            {#if hasProblems(s.delivery, view.end)}<span class="bad" title={t.hasWarnings}>✘</span>{/if}
            {#if s.mark.grade}<span class="grade">{s.mark.grade}</span>{/if}
            {#if s.mark.done}<span class="done" title={t.markedDone}><Check size={14} /></span>{/if}
          </button>
        </li>
      {/each}
    </ol>

    <div class="detail">
      {#if student}
        <div class="nav">
          <button class="icon" aria-label={t.previous} title={t.previous} disabled={grading.current === 0} onclick={() => move(-1)}>
            <ChevronLeft size={16} />
          </button>
          <div class="who">
            <p class="name">{studentName(student.delivery)}</p>
            <p class="muted mono">{student.delivery.file}</p>
          </div>
          <button
            class="icon"
            aria-label={t.next}
            title={t.next}
            disabled={grading.current === view.students.length - 1}
            onclick={() => move(1)}
          >
            <ChevronRight size={16} />
          </button>
        </div>
        {#if student.mark.ignored}<p class="missing">{t.ignoredHint}</p>{/if}
        {#if !student.project}
          <p class="missing">{t.noProject}</p>
          <button class="secondary" onclick={() => revealItemInDir(student.folder)}>{t.revealFolder}</button>
        {/if}

        <div class="marks">
          <label>
            {t.grade}
            <input
              value={student.mark.grade}
              oninput={(event) => grading.mark(grading.current, { grade: event.currentTarget.value })}
              autocomplete="off"
            />
          </label>
          <label class="check">
            <input
              type="checkbox"
              checked={student.mark.done}
              onchange={(event) => grading.mark(grading.current, { done: event.currentTarget.checked })}
            />
            {t.markedDone}
          </label>
        </div>
        <label class="comment">
          {t.comment}
          <textarea
            rows="3"
            value={student.mark.comment}
            oninput={(event) => grading.mark(grading.current, { comment: event.currentTarget.value })}
          ></textarea>
        </label>

        <DeliveryReport d={student.delivery} end={view.end} compact />
        <button
          class="secondary"
          onclick={() => grading.mark(grading.current, { ignored: !student.mark.ignored })}
        >
          {student.mark.ignored ? t.includeDelivery : t.ignoreDelivery}
        </button>
      {:else}
        <p class="muted">{t.pickStudent}</p>
      {/if}
    </div>

    <footer>
      <button class="secondary" onclick={exportCsv}>{t.exportCsv}</button>
      <button class="secondary" onclick={() => view && revealItemInDir(view.path)}>{t.revealGrading}</button>
    </footer>
  </aside>
{/if}

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    height: 100%;
    min-height: 0;
    padding: 2px 4px 0 8px;
  }

  header {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
  }

  .muted {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .mono {
    font-family: var(--font-mono);
  }

  .students {
    flex-shrink: 0;
    max-height: 32%;
    margin: 0;
    padding: 3px;
    overflow-y: auto;
    list-style: none;
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
  }

  .student {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 6px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .student:hover {
    background: var(--hover);
  }

  .student.current {
    background: var(--active);
  }

  .student.ignored .name {
    color: var(--text-muted);
    text-decoration: line-through;
  }

  .student .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .bad {
    color: var(--error);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .grade {
    font-family: var(--font-mono);
  }

  .done {
    display: grid;
    color: var(--success);
  }

  /* The padding keeps focus rings inside the scrolling box, where they'd be cut. */
  .detail {
    flex: 1;
    min-height: 0;
    padding: 3px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .nav {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .who {
    flex: 1;
    min-width: 0;
  }

  .who .name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .missing {
    color: var(--warning);
  }

  .marks {
    display: flex;
    align-items: flex-end;
    gap: 14px;
  }

  label {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .marks label:first-child input {
    width: 90px;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    padding-bottom: 7px;
    color: var(--text);
    font-size: var(--text-base);
    cursor: pointer;
  }

  .check input {
    accent-color: var(--text);
  }

  input:not([type="checkbox"]),
  textarea {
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
  }

  textarea {
    resize: vertical;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 8px 0 4px;
    border-top: 1px solid var(--border);
  }

  .icon {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 28px;
    height: 28px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .icon:hover:not(:disabled) {
    color: var(--text);
    background: var(--hover);
  }

  .icon:disabled {
    opacity: 0.35;
  }

  .secondary {
    width: fit-content;
    padding: 5px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .secondary:hover {
    background: var(--hover);
  }

  button:focus-visible,
  input:focus-visible,
  textarea:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
</style>
