<script lang="ts">
  import Toolbar from "$lib/components/Toolbar.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import EditorArea from "$lib/components/EditorArea.svelte";
  import BottomPanel from "$lib/components/BottomPanel.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import { onMount } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { handleShortcut } from "$lib/shortcuts";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";

  onMount(() => {
    if (!isTauri()) return;
    build.detectCompiler();
    const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
      if (!(await workspace.confirmQuit())) event.preventDefault();
    });
    return () => unlisten.then((stop) => stop());
  });
</script>

<svelte:window onkeydown={handleShortcut} />

<div class="app">
  <div class="area-toolbar"><Toolbar /></div>
  <div class="area-sidebar"><Sidebar /></div>
  <div class="area-editor"><EditorArea /></div>
  <div class="area-bottom"><BottomPanel /></div>
  <div class="area-status"><StatusBar /></div>
</div>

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
