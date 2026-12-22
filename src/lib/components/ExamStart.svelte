<script lang="ts">
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { clock, exam, examErrorText, isToday, longDate, parseTime, timeLeft } from "$lib/exam/exam.svelte";

  const t = $derived(i18n.t.exam);
  const info = $derived(exam.info);

  let now = $state(Date.now());
  let starting = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  const start = $derived(info ? parseTime(info.start).getTime() : 0);
  const end = $derived(info ? parseTime(info.end).getTime() : 0);
  const resuming = $derived(!!info?.started && !info.finished);
  const waiting = $derived(now < start);
  const ended = $derived(now >= end && !resuming);
  const left = $derived(start - now);
  const nowText = $derived(new Date(now).toLocaleTimeString(i18n.code, { hour: "2-digit", minute: "2-digit" }));

  async function begin() {
    starting = true;
    const result = await exam.start(ended);
    starting = false;
    error = result && examErrorText(result);
  }
</script>

<div class="screen" role="main">
  {#if exam.error}
    <div class="content">
      <p class="label">{t.mode}</p>
      <h1>{t.invalidTitle}</h1>
      <p class="note error">{examErrorText(exam.error)}</p>
      <div class="actions">
        <button class="primary-quiet" onclick={() => exam.quit()}>{t.quit}</button>
      </div>
    </div>
  {:else if info}
    <div class="content">
      <p class="label">{t.mode}</p>
      <h1>{info.title}</h1>
      {#if info.subtitle}<p class="subtitle">{info.subtitle}</p>{/if}

      <dl class="facts">
        <div>
          <dt>{t.schedule}</dt>
          <dd>
            {#if !isToday(info.start)}{longDate(info.start)},{/if}
            {clock(info.start)} – {clock(info.end)}
          </dd>
        </div>
        <div><dt>{t.now}</dt><dd>{nowText}</dd></div>
        <div><dt>{t.project}</dt><dd class="mono">{info.projectName}</dd></div>
      </dl>

      <div class="explain">
        <p>{t.willHappen}</p>
        <ul>
          {#if info.closesPrograms}<li>{t.closesPrograms}</li>{/if}
          <li>{t.onlyFolder}</li>
          <li>{info.closesPrograms ? t.logged : t.loggedNoClose}</li>
          <li>{t.toFinish}</li>
        </ul>
      </div>

      {#if resuming}
        <p class="note info">{format(t.resumeNote, { time: clock(info.started) })}</p>
      {:else if waiting}
        <p class="note warning" aria-live="polite">
          {#if !isToday(info.start)}
            {format(t.waitingDay, { date: longDate(info.start), time: clock(info.start), left: timeLeft(left) })}
          {:else if left > 60000}
            {format(t.waiting, { time: clock(info.start), left: timeLeft(left) })}
          {:else}
            {format(t.waitingSoon, { time: clock(info.start) })}
          {/if}
        </p>
      {:else if ended}
        <p class="note error">{format(t.ended, { time: clock(info.end) })}</p>
        <p class="note warning">{t.lateNote}</p>
      {/if}
      {#if info.finished && !resuming}
        <p class="note error">{format(t.finishedHere, { time: clock(info.finished) })}</p>
      {/if}
      {#if error}<p class="note error" role="alert">{error}</p>{/if}

      <div class="actions">
        <button class="secondary" onclick={() => exam.quit()}>{t.quit}</button>
        {#if ended}
          <button class="secondary" disabled={starting} onclick={begin}>{t.startLate}</button>
        {:else}
          <button class="run" disabled={waiting || starting} onclick={begin}>
            {resuming ? t.resume : t.start}
          </button>
        {/if}
      </div>
      {#if !exam.openedHere}<p class="hint">{t.quitLogged}</p>{/if}
    </div>
  {/if}
</div>

<style>
  .screen {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    justify-content: center;
    overflow-y: auto;
    padding: 48px 24px;
    background: var(--bg);
    user-select: text;
  }

  .content {
    width: min(480px, 100%);
    margin: auto 0;
  }

  .label {
    margin: 0 0 6px;
    color: var(--text-muted);
  }

  h1 {
    margin: 0 0 4px;
    font-size: 26px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .subtitle {
    margin: 0;
    color: var(--text-muted);
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: 28px;
    margin: 22px 0;
  }

  dt {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  dd {
    margin: 2px 0 0;
    font-size: 16px;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .explain {
    padding: 14px 16px;
    background: var(--surface);
    border-radius: var(--radius-panel);
  }

  .explain p {
    margin: 0 0 6px;
  }

  ul {
    margin: 0;
    padding-left: 18px;
    line-height: 1.6;
  }

  .note {
    margin: 16px 0 0;
    padding-left: 10px;
    border-left: 3px solid var(--info);
  }

  .note.warning {
    border-color: var(--warning);
  }

  .note.error {
    border-color: var(--error);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 24px;
  }

  .actions button {
    padding: 9px 18px;
    border-radius: var(--radius-control);
  }

  .secondary,
  .primary-quiet {
    border: 1px solid var(--border);
  }

  .secondary:hover,
  .primary-quiet:hover {
    background: var(--hover);
  }

  .run {
    font-weight: 600;
    color: var(--on-run);
    background: var(--run);
  }

  .run:disabled {
    opacity: 0.45;
  }

  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .hint {
    margin: 12px 0 0;
    text-align: right;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }
</style>
