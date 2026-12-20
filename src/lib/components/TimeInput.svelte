<script lang="ts">
  import { ChevronDown, ChevronUp } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";

  /** "19:00" */
  let { value = $bindable(), label }: { value: string; label: string } = $props();

  type Part = "hours" | "minutes";
  const MAX: Record<Part, number> = { hours: 23, minutes: 59 };

  const id = $props.id();
  const two = (n: number) => String(n).padStart(2, "0");
  const parts = $derived.by(() => {
    const [h = 0, m = 0] = value.split(":").map(Number);
    return { hours: h || 0, minutes: m || 0 };
  });

  let root: HTMLDivElement;
  const focusPart = (part: Part) => root.querySelector<HTMLElement>(`[data-part="${part}"]`)?.focus();
  const focusMinutes = () => focusPart("minutes");
  /** The first digit typed into a part, waiting for the second. */
  let typed = $state<{ part: Part; digit: number } | null>(null);

  function set(part: Part, n: number) {
    const next = { ...parts, [part]: Math.min(MAX[part], Math.max(0, n)) };
    value = `${two(next.hours)}:${two(next.minutes)}`;
  }

  const step = (part: Part, by: number) => set(part, parts[part] + by);

  function onKey(event: KeyboardEvent, part: Part) {
    const key = event.key;
    if (key === "ArrowUp" || key === "ArrowDown") {
      step(part, key === "ArrowUp" ? 1 : -1);
      typed = null;
    } else if (key === "Home" || key === "End") {
      set(part, key === "Home" ? 0 : MAX[part]);
    } else if (key === "Backspace" || key === "Delete") {
      set(part, 0);
      typed = null;
    } else if (/^\d$/.test(key)) {
      type(part, Number(key));
    } else if (key === ":" && part === "hours") {
      focusMinutes();
    } else return;
    event.preventDefault();
  }

  /** Two digits per part; a first digit that can't start a valid number is the whole part. */
  function type(part: Part, digit: number) {
    if (typed?.part === part) {
      set(part, typed.digit * 10 + digit);
      typed = null;
      if (part === "hours") focusMinutes();
    } else if (digit * 10 > MAX[part]) {
      set(part, digit);
      typed = null;
      if (part === "hours") focusMinutes();
    } else {
      set(part, digit);
      typed = { part, digit };
    }
  }
</script>

{#snippet arrows(part: Part, by: number, up: boolean)}
  <button
    type="button"
    tabindex="-1"
    aria-hidden="true"
    disabled={up ? parts[part] >= MAX[part] : parts[part] <= 0}
    onclick={() => {
      step(part, up ? by : -by);
      focusPart(part);
    }}
  >
    {#if up}<ChevronUp size={14} />{:else}<ChevronDown size={14} />{/if}
  </button>
{/snippet}

{#snippet box(part: Part)}
  <div class="part">
    <div class="steps">
      {@render arrows(part, 10, true)}
      {@render arrows(part, 1, true)}
    </div>
    <span
      class="digits"
      data-part={part}
      role="spinbutton"
      tabindex="0"
      aria-label={part === "hours" ? i18n.t.examTools.hours : i18n.t.examTools.minutes}
      aria-valuemin="0"
      aria-valuemax={MAX[part]}
      aria-valuenow={parts[part]}
      onkeydown={(event) => onKey(event, part)}
      onpointerdown={(event) => {
        event.preventDefault();
        event.currentTarget.focus();
      }}
      onblur={() => (typed = null)}>{two(parts[part])}</span
    >
    <div class="steps">
      {@render arrows(part, 10, false)}
      {@render arrows(part, 1, false)}
    </div>
  </div>
{/snippet}

<div class="field" bind:this={root} role="group" aria-labelledby="{id}-label">
  <span class="label" id="{id}-label">{label}</span>
  <div class="time">
    {@render box("hours")}
    <span class="colon">:</span>
    {@render box("minutes")}
  </div>
</div>

<style>
  .field {
    margin-bottom: 12px;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .label {
    display: block;
    margin-bottom: 4px;
  }

  .time {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    color: var(--text);
  }

  .part {
    display: flex;
    flex-direction: column;
    align-items: stretch;
  }

  .steps {
    display: flex;
  }

  .steps button {
    flex: 1;
    display: grid;
    place-items: center;
    height: 18px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .steps button:hover:not(:disabled) {
    color: var(--text);
    background: var(--hover);
  }

  .steps button:disabled {
    opacity: 0.3;
  }

  .digits {
    padding: 4px 6px;
    font-family: var(--font-mono);
    font-size: 18px;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.08em;
    text-align: center;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    cursor: default;
    user-select: none;
  }

  /* Lit on a click too, so it's clear which part the keys and arrows change. */
  .digits:focus {
    color: var(--yellow);
    border-color: var(--yellow);
  }

  .digits:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }

  .colon {
    padding: 0 2px;
    font-family: var(--font-mono);
    font-size: 18px;
  }
</style>
