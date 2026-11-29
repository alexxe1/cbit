import { workspace } from "$lib/editor/workspace.svelte";
import { build } from "$lib/build/build.svelte";

type Shortcut = {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  run: () => void;
};

const shortcuts: Shortcut[] = [
  { key: "n", ctrl: true, run: () => workspace.newFile() },
  { key: "o", ctrl: true, run: () => workspace.openFile() },
  { key: "s", ctrl: true, run: () => workspace.save() },
  { key: "s", ctrl: true, shift: true, run: () => workspace.saveAs() },
  { key: "s", ctrl: true, alt: true, run: () => workspace.saveAll() },
  { key: "w", ctrl: true, run: () => workspace.close() },
  // TODO (step 6): F9 should also run the program.
  { key: "f9", run: () => build.buildActive() },
  { key: "f9", ctrl: true, run: () => build.buildActive() },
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
