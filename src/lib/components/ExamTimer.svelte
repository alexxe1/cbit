<script lang="ts">
  import { onMount } from "svelte";
  import { Eye, EyeOff } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { clock, parseTime } from "$lib/exam/exam.svelte";

  let { start, end }: { start: string; end: string } = $props();

  const WARN_MINUTES = 15;
  const URGENT_MINUTES = 5;

  let now = $state(Date.now());
  let hidden = $state(false);

  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  /** Before the start time the whole duration is left. */
  const left = $derived(
    Math.max(0, parseTime(end).getTime() - Math.max(now, parseTime(start).getTime())),
  );
  const minutesLeft = $derived(left / 60000);

  function text(ms: number) {
    const total = Math.ceil(ms / 1000);
    const two = (n: number) => String(n).padStart(2, "0");
    return `${Math.floor(total / 3600)}:${two(Math.floor(total / 60) % 60)}:${two(total % 60)}`;
  }

  const t = $derived(i18n.t.exam);
</script>

<div class="timer" title={format(t.endsAt, { time: clock(end) })}>
  {#if !hidden}
    <span
      class="left"
      class:warn={minutesLeft <= WARN_MINUTES}
      class:urgent={minutesLeft <= URGENT_MINUTES}
      role="timer"
      aria-label={t.timeLeft}
    >
      {text(left)}
    </span>
  {/if}
  <button
    class="toggle"
    aria-label={hidden ? t.showTimer : t.hideTimer}
    title={hidden ? t.showTimer : t.hideTimer}
    aria-pressed={hidden}
    onclick={() => (hidden = !hidden)}
  >
    {#if hidden}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
  </button>
</div>

<style>
  .timer {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .left {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .left.warn {
    color: var(--warning);
  }

  .left.urgent {
    color: var(--error);
    font-weight: 600;
  }

  .toggle {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .toggle:hover {
    background: var(--hover);
    color: var(--text);
  }

  .toggle:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
</style>
