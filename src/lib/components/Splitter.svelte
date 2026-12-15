<script lang="ts">
  /**
   * A handle on one edge of a panel that resizes it by dragging, or with the arrow keys when it
   * has focus. Double-click puts the default size back.
   */
  type Props = {
    /** The panel's edge the handle sits on. */
    edge: "left" | "right" | "top";
    value: number;
    min: number;
    /** Share of the window's width (or height, on the top edge). */
    max: number;
    defaultValue: number;
    label: string;
    /** While dragging, on every move. */
    onresize: (size: number) => void;
    /** When the size is final (drag released, key pressed, reset). */
    oncommit: (size: number) => void;
  };

  let { edge, value, min, max, defaultValue, label, onresize, oncommit }: Props = $props();

  const horizontal = $derived(edge === "top");
  // Dragging away from the panel makes it bigger: right for the tree, left and up for the others.
  const direction = $derived(edge === "right" ? 1 : -1);
  let start: { position: number; size: number } | null = null;
  let dragging = $state(false);

  function clamp(size: number): number {
    const limit = max * (horizontal ? window.innerHeight : window.innerWidth);
    return Math.round(Math.min(Math.max(size, min), Math.max(min, limit)));
  }

  function onpointerdown(event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    start = { position: horizontal ? event.clientY : event.clientX, size: value };
    dragging = true;
  }

  function onpointermove(event: PointerEvent) {
    if (!start) return;
    const moved = (horizontal ? event.clientY : event.clientX) - start.position;
    onresize(clamp(start.size + moved * direction));
  }

  function onpointerup() {
    if (!start) return;
    start = null;
    dragging = false;
    oncommit(value);
  }

  function onkeydown(event: KeyboardEvent) {
    const grow = horizontal ? "ArrowUp" : edge === "right" ? "ArrowRight" : "ArrowLeft";
    const shrink = horizontal ? "ArrowDown" : edge === "right" ? "ArrowLeft" : "ArrowRight";
    const step = event.shiftKey ? 50 : 10;
    if (event.key === grow) oncommit(clamp(value + step));
    else if (event.key === shrink) oncommit(clamp(value - step));
    else if (event.key === "Home") oncommit(clamp(defaultValue));
    else return;
    event.preventDefault();
  }
</script>

<!-- A focusable separator is the ARIA window-splitter pattern; Svelte counts it as static. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="splitter {edge}"
  class:dragging
  role="separator"
  aria-orientation={horizontal ? "horizontal" : "vertical"}
  aria-label={label}
  aria-valuenow={value}
  aria-valuemin={min}
  tabindex="0"
  {onpointerdown}
  {onpointermove}
  {onpointerup}
  onpointercancel={onpointerup}
  ondblclick={() => oncommit(clamp(defaultValue))}
  {onkeydown}
></div>

<style>
  /* The handle covers the gap between panels; the line only shows on hover, drag or focus. */
  .splitter {
    position: absolute;
    z-index: 5;
    touch-action: none;
  }

  .splitter::after {
    position: absolute;
    content: "";
    background: transparent;
    border-radius: 2px;
    transition: background 0.1s;
  }

  .splitter:hover::after,
  .splitter.dragging::after,
  .splitter:focus-visible::after {
    background: var(--focus);
  }

  .splitter:focus-visible {
    outline: none;
  }

  .left,
  .right {
    top: 0;
    bottom: 0;
    width: var(--gap);
    cursor: col-resize;
  }

  .left {
    left: calc(-1 * var(--gap));
  }

  .right {
    right: calc(-1 * var(--gap));
  }

  .left::after,
  .right::after {
    top: 0;
    bottom: 0;
    left: calc(50% - 1px);
    width: 2px;
  }

  .top {
    top: calc(-1 * var(--gap));
    right: 0;
    left: 0;
    height: var(--gap);
    cursor: row-resize;
  }

  .top::after {
    top: calc(50% - 1px);
    right: 0;
    left: 0;
    height: 2px;
  }
</style>
