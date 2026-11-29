import { workspace } from "$lib/editor/workspace.svelte";

type Shortcut = {
  key: string;
  shift?: boolean;
  alt?: boolean;
  run: () => void;
};

const shortcuts: Shortcut[] = [
  { key: "n", run: () => workspace.newFile() },
  { key: "o", run: () => workspace.openFile() },
  { key: "s", run: () => workspace.save() },
  { key: "s", shift: true, run: () => workspace.saveAs() },
  { key: "s", alt: true, run: () => workspace.saveAll() },
  { key: "w", run: () => workspace.close() },
];

/** Global Ctrl (Cmd on macOS) shortcuts. Editing shortcuts like Ctrl+Z are handled by CodeMirror. */
export function handleShortcut(event: KeyboardEvent) {
  if (!(event.ctrlKey || event.metaKey)) return;

  const key = event.key.toLowerCase();
  const shortcut = shortcuts.find(
    (s) => s.key === key && !!s.shift === event.shiftKey && !!s.alt === event.altKey,
  );
  if (!shortcut) return;

  event.preventDefault();
  shortcut.run();
}
