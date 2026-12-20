<script lang="ts">
  import type { Snippet } from "svelte";

  /** A button that acts only after being held down, for what can't be undone. */
  let {
    onhold,
    canStart = () => true,
    disabled = false,
    title,
    children,
  }: {
    onhold: () => void;
    /** Checked when the press starts: false stops it before the fill begins. */
    canStart?: () => boolean;
    disabled?: boolean;
    title: string;
    children: Snippet;
  } = $props();

  const HOLD_MS = 1500;

  let holding = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function press() {
    if (disabled || holding || !canStart()) return;
    holding = true;
    timer = setTimeout(() => {
      holding = false;
      onhold();
    }, HOLD_MS);
  }

  function release() {
    clearTimeout(timer);
    holding = false;
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key !== " " && event.key !== "Enter") return;
    event.preventDefault();
    if (!event.repeat) press();
  }

  function onKeyUp(event: KeyboardEvent) {
    if (event.key === " " || event.key === "Enter") release();
  }
</script>

<button
  type="button"
  class="hold"
  class:holding
  {disabled}
  {title}
  style:--hold-ms="{HOLD_MS}ms"
  onpointerdown={(event) => event.button === 0 && press()}
  onpointerup={release}
  onpointerleave={release}
  onpointercancel={release}
  onkeydown={onKeyDown}
  onkeyup={onKeyUp}
  onblur={release}
>
  <span class="fill" aria-hidden="true"></span>
  <span class="text">{@render children()}</span>
</button>

<style>
  .hold {
    position: relative;
    overflow: hidden;
    padding: 8px 16px;
    font-weight: 600;
    color: var(--on-run);
    background: var(--run);
    border-radius: var(--radius-control);
    user-select: none;
  }

  .hold:disabled {
    opacity: 0.5;
  }

  .hold:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  /* How long is left to hold: the fill grows while pressed and snaps back on release. */
  .fill {
    position: absolute;
    inset: 0;
    background: rgba(0, 0, 0, 0.22);
    transform: scaleX(0);
    transform-origin: left;
  }

  .holding .fill {
    transform: scaleX(1);
    transition: transform var(--hold-ms) linear;
  }

  .text {
    position: relative;
  }
</style>
