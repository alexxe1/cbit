import { isTauri } from "@tauri-apps/api/core";
import { Menu } from "@tauri-apps/api/menu";
import { debug } from "$lib/debug/debugger.svelte";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { workspace } from "./workspace.svelte";

/**
 * The editor's right-click menu. It's a native menu, like the webview's own, so cut, copy and
 * paste are the system's; the webview's menu can't take items of cbit's.
 */
export async function showEditorMenu(event: MouseEvent) {
  if (!isTauri()) return; // the browser keeps its own menu
  event.preventDefault();
  const t = i18n.t.editorMenu;
  const watched = debug.active ? workspace.expressionToWatch({ x: event.clientX, y: event.clientY }) : null;
  const menu = await Menu.new({
    items: [
      ...(watched
        ? [{ text: format(t.watch, { expression: watched }), action: () => debug.addWatch(watched) }, { item: "Separator" as const }]
        : []),
      { item: "Cut", text: t.cut },
      { item: "Copy", text: t.copy },
      { item: "Paste", text: t.paste },
      { item: "SelectAll", text: t.selectAll },
      { item: "Separator" },
      { text: t.format, accelerator: "CmdOrCtrl+Shift+F", action: () => workspace.format() },
    ],
  });
  await menu.popup();
}
