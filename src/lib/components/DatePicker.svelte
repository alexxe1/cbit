<script lang="ts">
  import { ChevronLeft, ChevronRight } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";

  /** "2027-04-20" */
  let { value = $bindable(), label }: { value: string; label: string } = $props();

  const id = $props.id();
  let open = $state(false);
  let root: HTMLDivElement;

  const two = (n: number) => String(n).padStart(2, "0");
  const toText = (date: Date) => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  /** Today until there's a value. */
  function toDate(text: string) {
    const [y, m, d] = text.split("-").map(Number);
    const date = new Date(y, m - 1, d);
    return Number.isNaN(date.getTime()) ? new Date() : date;
  }

  const selected = $derived(toDate(value));
  let shown = $state(new Date());
  const today = toText(new Date());

  const longDate = $derived(
    new Intl.DateTimeFormat(i18n.code, { weekday: "long", day: "numeric", month: "long", year: "numeric" }),
  );
  const monthTitle = $derived(new Intl.DateTimeFormat(i18n.code, { month: "long", year: "numeric" }).format(shown));
  /** Monday first, as in the calendars of most of the world. */
  const weekdays = $derived.by(() => {
    const formatter = new Intl.DateTimeFormat(i18n.code, { weekday: "narrow" });
    return Array.from({ length: 7 }, (_, i) => formatter.format(new Date(2024, 0, 1 + i)));
  });
  const cells = $derived.by(() => {
    const first = new Date(shown.getFullYear(), shown.getMonth(), 1);
    const offset = (first.getDay() + 6) % 7;
    const days = new Date(shown.getFullYear(), shown.getMonth() + 1, 0).getDate();
    return [
      ...Array.from({ length: offset }, () => null),
      ...Array.from({ length: days }, (_, i) => toText(new Date(shown.getFullYear(), shown.getMonth(), i + 1))),
    ];
  });

  function toggle() {
    open = !open;
    if (open) shown = new Date(selected.getFullYear(), selected.getMonth(), 1);
  }

  function move(months: number) {
    shown = new Date(shown.getFullYear(), shown.getMonth() + months, 1);
  }

  function pick(day: string) {
    value = day;
    open = false;
    root.querySelector<HTMLButtonElement>(".field-button")?.focus();
  }

  /** Arrow keys move the day, as in a native calendar. */
  function onKey(event: KeyboardEvent) {
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[event.key];
    if (event.key === "Escape") {
      event.stopPropagation();
      event.preventDefault();
      open = false;
    } else if (step) {
      event.preventDefault();
      const next = new Date(selected.getFullYear(), selected.getMonth(), selected.getDate() + step);
      value = toText(next);
      shown = new Date(next.getFullYear(), next.getMonth(), 1);
      requestAnimationFrame(() => root.querySelector<HTMLButtonElement>(".day.selected")?.focus());
    }
  }

  function onWindowPointer(event: PointerEvent) {
    if (open && !root.contains(event.target as Node)) open = false;
  }
</script>

<svelte:window onpointerdown={onWindowPointer} />

<div class="picker" bind:this={root}>
  <span class="label" id="{id}-label">{label}</span>
  <button
    type="button"
    class="field-button"
    aria-labelledby="{id}-label {id}-value"
    aria-expanded={open}
    onclick={toggle}
  >
    <span id="{id}-value">{longDate.format(selected)}</span>
  </button>
  {#if open}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="calendar" role="dialog" aria-label={label} tabindex="-1" onkeydown={onKey}>
      <div class="head">
        <button type="button" class="nav" aria-label={i18n.t.examTools.previousMonth} onclick={() => move(-1)}>
          <ChevronLeft size={16} />
        </button>
        <span class="month">{monthTitle}</span>
        <button type="button" class="nav" aria-label={i18n.t.examTools.nextMonth} onclick={() => move(1)}>
          <ChevronRight size={16} />
        </button>
      </div>
      <div class="grid">
        {#each weekdays as weekday, i (i)}<span class="weekday">{weekday}</span>{/each}
        {#each cells as day, i (day ?? `empty-${i}`)}
          {#if day}
            <button
              type="button"
              class="day"
              class:selected={day === value}
              class:today={day === today}
              aria-pressed={day === value}
              tabindex={day === value ? 0 : -1}
              onclick={() => pick(day)}
            >
              {Number(day.slice(8))}
            </button>
          {:else}
            <span></span>
          {/if}
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    margin-bottom: 12px;
  }

  .label {
    display: block;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .field-button {
    display: block;
    width: 100%;
    margin-top: 4px;
    padding: 6px 9px;
    font: inherit;
    font-size: var(--text-base);
    text-align: left;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .field-button::first-letter {
    text-transform: uppercase;
  }

  .calendar {
    position: absolute;
    z-index: 2;
    top: calc(100% + 4px);
    left: 0;
    width: 252px;
    padding: 10px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.3);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 6px;
  }

  .month {
    font-weight: 600;
  }

  .month::first-letter {
    text-transform: uppercase;
  }

  .nav {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    color: var(--text);
    background: none;
    border: none;
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
    text-align: center;
  }

  .weekday {
    padding: 4px 0;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .day {
    height: 30px;
    font: inherit;
    font-size: var(--text-sm);
    color: var(--text);
    background: none;
    border: 1px solid transparent;
    border-radius: var(--radius-control);
    cursor: pointer;
    font-variant-numeric: tabular-nums;
  }

  .nav:hover,
  .day:hover {
    background: var(--hover);
  }

  .day.today {
    border-color: var(--border);
  }

  .day.selected {
    color: var(--surface);
    background: var(--text);
  }

  .field-button:focus-visible,
  .nav:focus-visible,
  .day:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
</style>
