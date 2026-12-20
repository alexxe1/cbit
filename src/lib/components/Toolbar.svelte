<script lang="ts">
  import {
    FilePlus,
    FolderOpen,
    Save,
    SavePen,
    SaveAll,
    Undo2,
    Redo2,
    Play,
    RefreshCw,
    Square,
    ZoomOut,
    ZoomIn,
    Settings,
    Presentation,
    Bug,
    StepForward,
    RedoDot,
    ArrowDownToDot,
    ArrowUpFromDot,
  } from "@lucide/svelte";
  import type { Component } from "svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { project } from "$lib/project/project.svelte";
  import { newDialog } from "$lib/project/newDialog.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { preferences } from "$lib/settings/preferences.svelte";
  import { build } from "$lib/build/build.svelte";
  import { terminal } from "$lib/terminal.svelte";
  import { format } from "$lib/i18n/i18n.svelte";
  import { debug } from "$lib/debug/debugger.svelte";
  import { presentation } from "$lib/presentation.svelte";
  import { exam } from "$lib/exam/exam.svelte";
  import ExamTimer from "./ExamTimer.svelte";

  type IconButton = {
    icon: Component;
    label: string;
    shortcut?: string;
    action?: () => void;
    /** For toggles: whether it's on. */
    pressed?: boolean;
  };

  const t = $derived(i18n.t.toolbar);

  const fileButtons = $derived<IconButton[]>([
    { icon: FilePlus, label: t.newFile, shortcut: "Ctrl+N", action: () => newDialog.show() },
    ...(settings.examLocked ? [] : [{ icon: FolderOpen, label: t.open, shortcut: "Ctrl+O", action: () => project.openDialog() }]),
    { icon: Save, label: t.save, shortcut: "Ctrl+S", action: () => workspace.save() },
    { icon: SavePen, label: t.saveAs, shortcut: "Ctrl+Shift+S", action: () => workspace.saveAs() },
    { icon: SaveAll, label: t.saveAll, shortcut: "Ctrl+Alt+S", action: () => workspace.saveAll() },
  ]);

  const editButtons = $derived<IconButton[]>([
    { icon: Undo2, label: t.undo, shortcut: "Ctrl+Z", action: () => workspace.undo() },
    { icon: Redo2, label: t.redo, shortcut: "Ctrl+Y", action: () => workspace.redo() },
  ]);

  const zoomButtons = $derived<IconButton[]>([
    { icon: ZoomOut, label: t.zoomOut, shortcut: "Ctrl+-", action: () => settings.zoom(-1) },
    { icon: ZoomIn, label: t.zoomIn, shortcut: "Ctrl++", action: () => settings.zoom(1) },
    // Presentation mode is for the teacher's projector, not for an exam.
    ...(exam.active
      ? []
      : [
          {
            icon: Presentation,
            label: t.presentation,
            shortcut: "F10",
            action: () => presentation.toggle(),
            pressed: presentation.active,
          },
        ]),
    { icon: Settings, label: t.preferences, shortcut: "Ctrl+,", action: () => preferences.show() },
  ]);

  const d = $derived(i18n.t.debug);
  const paused = $derived(debug.status === "paused");
  const programRunning = $derived(!debug.active && (build.running || terminal.running));

  /** Steps only work while the program is paused. */
  const stepButtons = $derived<IconButton[]>([
    { icon: StepForward, label: d.continue, shortcut: "F8", action: () => debug.continue() },
    { icon: RedoDot, label: d.next, shortcut: "F7", action: () => debug.next() },
    { icon: ArrowDownToDot, label: d.stepInto, shortcut: "Shift+F7", action: () => debug.stepInto() },
    { icon: ArrowUpFromDot, label: d.stepOut, shortcut: "Ctrl+F7", action: () => debug.stepOut() },
  ]);

  function tooltip(label: string, shortcut?: string) {
    return shortcut ? `${label} (${shortcut})` : label;
  }

  const buildStatus = $derived.by(() => {
    const s = i18n.t.status;
    switch (build.status) {
      case "building":
        return s.building;
      case "succeeded":
        return format(s.built, {
          seconds: (build.durationMs / 1000).toLocaleString(i18n.code, { maximumFractionDigits: 1 }),
        });
      case "failed":
        return s.buildFailed;
      default:
        return s.notBuilt;
    }
  });
</script>

{#snippet iconGroup(buttons: IconButton[])}
  <div class="icons">
    {#each buttons as button}
      <button
        class="icon"
        class:on={button.pressed}
        title={tooltip(button.label, button.shortcut)}
        aria-label={button.label}
        aria-pressed={button.pressed}
        onclick={button.action}
      >
        <button.icon size={17} strokeWidth={1.75} />
      </button>
    {/each}
  </div>
{/snippet}

<header class="toolbar">
  {@render iconGroup(fileButtons)}
  <span class="divider" aria-hidden="true"></span>
  {@render iconGroup(editButtons)}
  <span class="divider" aria-hidden="true"></span>

  <div class="build" role="group" aria-label={t.build}>
    <button
      class="run"
      title={tooltip(t.buildAndRun, "F9")}
      disabled={!build.canBuild}
      onclick={() => build.runActive()}
    >
      <Play size={14} strokeWidth={2.5} />
      {t.run}
      <kbd>F9</kbd>
    </button>
    <button
      class="segment"
      title={tooltip(t.build, "Ctrl+F9")}
      disabled={!build.canBuild}
      onclick={() => build.buildActive()}
    >
      {t.build}
    </button>
    <button
      class="segment icon-only"
      title={t.rebuildAll}
      aria-label={t.rebuildAll}
      disabled={!build.canBuild}
      onclick={() => build.buildActive({ clean: true })}
    >
      <RefreshCw size={15} strokeWidth={1.75} />
    </button>
    <!-- While debugging, the debugger's own stop is the one that ends the program. -->
    <button
      class="segment icon-only stop"
      class:running={programRunning}
      title={programRunning ? t.stopRunning : t.stop}
      aria-label={programRunning ? t.stopRunning : t.stop}
      disabled={debug.active}
      onclick={() => build.stop()}
    >
      <Square size={13} strokeWidth={2} fill={programRunning ? "currentColor" : "none"} />
    </button>
  </div>

  <span class="build-status {build.status}" role="status">{buildStatus}</span>
  <span class="divider" aria-hidden="true"></span>

  <div class="icons" role="group" aria-label={d.panel}>
    <button
      class="icon"
      class:on={debug.active}
      title={tooltip(d.start, "F8")}
      aria-label={d.start}
      aria-pressed={debug.active}
      disabled={debug.active || !build.canBuild}
      onclick={() => debug.start()}
    >
      <Bug size={17} strokeWidth={1.75} />
    </button>
    {#each stepButtons as button}
      <button
        class="icon"
        title={tooltip(button.label, button.shortcut)}
        aria-label={button.label}
        disabled={!paused}
        onclick={button.action}
      >
        <button.icon size={17} strokeWidth={1.75} />
      </button>
    {/each}
    <button
      class="icon debug-stop"
      class:running={debug.active}
      title={tooltip(d.stop, "Shift+F8")}
      aria-label={d.stop}
      disabled={!debug.active}
      onclick={() => debug.stop()}
    >
      <Square size={14} strokeWidth={2} fill={debug.active ? "currentColor" : "none"} />
    </button>
  </div>

  <div class="spacer"></div>
  {#if exam.active && exam.info}
    <ExamTimer start={exam.info.start} end={exam.info.end} started={exam.info.started} />
    <button class="exam-finish" onclick={() => (exam.finishing = true)}>{i18n.t.exam.finish}</button>
  {/if}
  {@render iconGroup(zoomButtons)}
</header>

<style>
  .exam-finish {
    height: 30px;
    white-space: nowrap;
    padding: 0 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
  }

  .exam-finish:hover {
    background: var(--hover);
  }

  .exam-finish:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  /* A narrow window (or presentation mode) gets a second row rather than squeezed buttons. */
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }

  .toolbar > :not(.spacer) {
    flex-shrink: 0;
  }

  /* Groups are told apart by a line, not boxes: only the build group has a frame. */
  .divider {
    width: 1px;
    height: 20px;
    background: var(--border);
  }

  .icons {
    display: flex;
    gap: 1px;
  }

  .icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .icon:hover {
    color: var(--text);
    background: var(--hover);
  }

  .icon:active {
    background: var(--active);
  }

  .icon:disabled {
    opacity: 0.4;
    background: none;
    color: var(--text-muted);
  }

  .icon.on {
    color: var(--yellow);
  }

  /* Debugging: the bug stays lit while the session lasts. */
  .icon.on:disabled {
    opacity: 1;
    color: var(--yellow);
  }

  .debug-stop.running {
    color: var(--error);
  }

  .build {
    display: flex;
    height: 30px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    overflow: hidden;
  }

  /* The group clips its children (overflow: hidden), so draw the focus ring inside. */
  .build button:focus-visible {
    outline-offset: -2px;
  }

  .run {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 12px;
    font-weight: 600;
    color: var(--on-run);
    background: var(--run);
  }

  .run:not(:disabled):hover {
    filter: brightness(1.08);
  }

  /* Nothing to build: the one filled button goes quiet too. */
  .run:disabled {
    opacity: 0.4;
    color: var(--text-muted);
    background: none;
  }

  .run kbd {
    font-family: inherit;
    font-size: var(--text-sm);
    font-weight: 400;
    opacity: 0.7;
  }

  .segment {
    display: flex;
    align-items: center;
    padding: 0 12px;
    border-left: 1px solid var(--border);
  }

  .segment.icon-only {
    width: 32px;
    justify-content: center;
    padding: 0;
    color: var(--text-muted);
  }

  .segment:not(:disabled):hover {
    color: var(--text);
    background: var(--hover);
  }

  .segment:disabled {
    opacity: 0.4;
    background: none;
    color: var(--text-muted);
  }

  /* Only lights up while there's something to stop. */
  .stop.running,
  .stop.running:hover {
    color: var(--error);
    background: color-mix(in srgb, var(--error) 14%, transparent);
  }

  .build-status {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .build-status.succeeded {
    color: var(--success);
  }

  .build-status.failed {
    color: var(--error);
  }

  .spacer {
    flex: 1;
  }
</style>
