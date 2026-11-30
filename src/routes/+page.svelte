<script lang="ts">
  import Toolbar from "$lib/components/Toolbar.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import EditorArea from "$lib/components/EditorArea.svelte";
  import BottomPanel from "$lib/components/BottomPanel.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import NewDialog from "$lib/components/NewDialog.svelte";
  import ContextMenu from "$lib/components/ContextMenu.svelte";
  import { onMount } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { handleShortcut } from "$lib/shortcuts";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";
  import { project } from "$lib/project/project.svelte";

  // The webview's own menu (reload, inspect...) makes no sense in an app. The editor and text
  // fields keep it for now, for copy and paste.
  function onContextMenu(event: MouseEvent) {
    const target = event.target as HTMLElement;
    if (!target.closest(".cm-editor, input, textarea")) event.preventDefault();
  }

  onMount(() => {
    if (!isTauri()) return;
    build.detectCompiler();
    const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
      if (!(await workspace.confirmQuit())) event.preventDefault();
    });
    return () => unlisten.then((stop) => stop());
  });
</script>

<!-- Files may have been added or removed outside cbit while it was in the background. -->
<svelte:window onkeydown={handleShortcut} onfocus={() => project.refresh()} oncontextmenu={onContextMenu} />

<div class="app">
  <div class="area-toolbar"><Toolbar /></div>
  <div class="area-sidebar"><Sidebar /></div>
  <div class="area-editor"><EditorArea /></div>
  <div class="area-bottom"><BottomPanel /></div>
  <div class="area-status"><StatusBar /></div>
</div>

<NewDialog />
<ContextMenu />

<style>
  .app {
    display: grid;
    grid-template-areas:
      "toolbar toolbar"
      "sidebar editor"
      "sidebar bottom"
      "status  status";
    grid-template-columns: 200px 1fr;
    grid-template-rows: auto 1fr 170px 26px;
    gap: var(--gap);
    height: 100vh;
    padding: var(--gap) var(--gap) 2px;
  }

  .area-toolbar { grid-area: toolbar; }
  .area-sidebar { grid-area: sidebar; }
  .area-editor  { grid-area: editor; }
  .area-bottom  { grid-area: bottom; }
  .area-status  { grid-area: status; }

  /* Grid cells won't shrink below their content by default; this lets inner panels scroll. */
  .app > div {
    min-height: 0;
    min-width: 0;
  }
</style>
