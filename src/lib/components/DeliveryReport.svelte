<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { clock } from "$lib/exam/exam.svelte";
  import { diffLines } from "$lib/exam/diff";
  import {
    alerts,
    changesWhileClosed,
    attempt,
    checkMark,
    count,
    describe,
    finishedEntry,
    startedAt,
    studentName,
    studentNote,
    warnings,
    type Delivery,
  } from "$lib/exam/review";

  /** `compact`: no name or file line, for where they already show (the grading panel). */
  let { d, end, compact = false }: { d: Delivery; end: string; compact?: boolean } = $props();

  const t = $derived(i18n.t.examTools);
  const finished = $derived(finishedEntry(d));
  const started = $derived(startedAt(d));
  const note = $derived(studentNote(d));
  const alertList = $derived(alerts(d, end));
  const changes = $derived(changesWhileClosed(d));
  const counted = (n: number, one: string, many: string) => (n === 1 ? one : format(many, { count: n }));
  const facts = $derived(
    [
      started ? format(t.started, { time: clock(started) }) : "",
      finished ? format(t.finished, { time: clock(finished.time) }) : t.notFinished,
      // A simulated exam closes nothing: only what it would have closed.
      count(d, "would_close") && !count(d, "closed")
        ? counted(count(d, "would_close"), t.wouldCloseOne, t.wouldCloseCount)
        : counted(count(d, "closed"), t.closedOne, t.closedCount),
      counted(count(d, "build"), t.buildOne, t.buildCount),
    ]
      .filter(Boolean)
      .join(", "),
  );
</script>

<div class="report">
  {#if !compact}
    <span class="who">{studentName(d)}</span>
    <span class="mono file">{d.file}</span>
  {/if}
  <span class="checks">
    <span class:bad={d.exam !== "same"}>
      {checkMark(d.exam === "same")}
      {t.examFile}{d.exam === "different" ? `: ${t.different}` : d.exam === "missing" ? `: ${t.missing}` : ""}
    </span>
    <span class:bad={d.log !== "ok"}>
      {checkMark(d.log === "ok")}
      {t.log}{d.log === "broken" ? `: ${format(t.logBroken, { count: d.brokenLines })}` : d.log === "missing" ? `: ${t.missing}` : ""}
    </span>
    <span class:bad={d.files !== "same"}>
      {checkMark(d.files === "same")}
      {t.files}{d.files === "different" ? `: ${t.different}` : d.files === "unknown" ? `: ${t.unknown}` : ""}
    </span>
    <span class="mono code">{t.code} {d.code}</span>
  </span>
  <span class="facts">{facts}</span>
  {#if alertList.length}
    <ul class="alerts">
      {#each alertList as alert}<li>{alert}</li>{/each}
    </ul>
  {/if}
  {#each changes as change (change.time + change.name)}
    <details class="change">
      <summary>{format(t.viewChanges, { name: change.name, time: clock(change.time) })}</summary>
      <p class="muted">
        {change.beforeFrom
          ? format(change.beforeFrom.kind === "suspended" ? t.changesSinceClose : t.changesSinceBuild, {
              time: clock(change.beforeFrom.time),
            })
          : t.changesNew}
        {#if change.after === null}{t.changesDeleted}{/if}
      </p>
      <pre class="diff">{#each diffLines(change.before ?? "", change.after ?? "") as line}{#if line.kind === "gap"}<span
              class="gap">{format(t.diffGap, { count: line.count })}</span
            >{:else}<span class={line.kind}>{line.kind === "added" ? "+ " : line.kind === "removed" ? "- " : "  "}{line.text}</span
            >{/if}{/each}</pre>
    </details>
  {/each}
  {#if note}
    <p class="note"><span class="note-label">{t.studentNote}</span>{note}</p>
  {/if}

  <details class="log">
    <summary>{t.viewLog}</summary>
    {#if !d.entries.length}<p class="empty">{t.noEvents}</p>{/if}
    <ol class="events" aria-label={t.events}>
      {#each d.entries as e (e.n)}
        <li class:earlier={!attempt(d).includes(e)}>
          <span class="mono time">{clock(e.time)}</span>
          <span>{describe(e)}</span>
          {#each warnings(e, end) as warning}<span class="bad">{warning}</span>{/each}
          {#if e.kind === "build"}
            <details class="code-snapshot">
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
</div>

<style>
  .report {
    display: grid;
    gap: 3px;
    min-width: 0;
  }

  .who {
    font-weight: 600;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .file,
  .facts {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    color: var(--success);
  }

  .checks .code {
    color: var(--text);
  }

  .bad {
    color: var(--error);
  }

  .alerts {
    margin: 2px 0;
    padding-left: 18px;
    color: var(--error);
  }

  .alerts li {
    padding: 1px 0;
  }

  .muted {
    margin: 4px 0;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .diff span {
    display: block;
    white-space: pre;
  }

  .diff .added {
    color: var(--success);
  }

  .diff .removed {
    color: var(--error);
  }

  .diff .gap {
    color: var(--text-muted);
    font-style: italic;
  }

  .note {
    margin: 4px 0 0;
    padding-left: 10px;
    border-left: 3px solid var(--info);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .note-label {
    display: block;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  summary {
    width: fit-content;
    color: var(--info);
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }

  .log {
    margin-top: 4px;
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
    min-width: 0;
  }

  .time {
    color: var(--text-muted);
  }

  /* Before this student's attempt: an earlier student on the same computer. */
  .earlier {
    opacity: 0.55;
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
</style>
