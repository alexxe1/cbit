import { workspace } from "$lib/editor/workspace.svelte";
import { build } from "$lib/build/build.svelte";
import { project } from "$lib/project/project.svelte";
import { newDialog } from "$lib/project/newDialog.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { preferences } from "$lib/settings/preferences.svelte";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

async function toggleFullscreen() {
  if (!isTauri()) return;
  const window = getCurrentWindow();
  await window.setFullscreen(!(await window.isFullscreen()));
}

type Shortcut = {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  run: () => void;
};

const shortcuts: Shortcut[] = [
  { key: "n", ctrl: true, run: () => newDialog.show() },
  { key: "o", ctrl: true, run: () => project.openDialog() },
  { key: "s", ctrl: true, run: () => workspace.save() },
  { key: "s", ctrl: true, shift: true, run: () => workspace.saveAs() },
  { key: "s", ctrl: true, alt: true, run: () => workspace.saveAll() },
  { key: "w", ctrl: true, run: () => workspace.close() },
  { key: "pageup", ctrl: true, shift: true, run: () => workspace.moveActive(-1) },
  { key: "pagedown", ctrl: true, shift: true, run: () => workspace.moveActive(1) },
  // "=" is the unshifted "+" key on most layouts.
  { key: "+", ctrl: true, run: () => settings.zoom(1) },
  { key: "=", ctrl: true, run: () => settings.zoom(1) },
  { key: "+", ctrl: true, shift: true, run: () => settings.zoom(1) },
  { key: "-", ctrl: true, run: () => settings.zoom(-1) },
  { key: "0", ctrl: true, run: () => settings.resetZoom() },
  { key: ",", ctrl: true, run: () => preferences.show() },
  { key: "f9", run: () => build.runActive() },
  { key: "f9", ctrl: true, run: () => build.buildActive() },
  { key: "f11", run: toggleFullscreen },
];

/** App-wide shortcuts. Ctrl also matches Cmd on macOS. Editing keys like Ctrl+Z belong to CodeMirror. */
export function handleShortcut(event: KeyboardEvent) {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey || event.metaKey;
  const shortcut = shortcuts.find(
    (s) =>
      s.key === key &&
      !!s.ctrl === ctrl &&
      !!s.shift === event.shiftKey &&
      !!s.alt === event.altKey,
  );
  if (!shortcut) return;

  event.preventDefault();
  shortcut.run();
}
