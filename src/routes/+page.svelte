<script lang="ts">
  import Toolbar from "$lib/components/Toolbar.svelte";
  import { presentation } from "$lib/presentation.svelte";
  import NoticeToast from "$lib/components/NoticeToast.svelte";
  import ImportDialog from "$lib/components/ImportDialog.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import EditorArea from "$lib/components/EditorArea.svelte";
  import { compilers } from "$lib/build/compilers.svelte";
  import UpdateToast from "$lib/components/UpdateToast.svelte";
  import BottomPanel from "$lib/components/BottomPanel.svelte";
  import DebugPanel from "$lib/components/DebugPanel.svelte";
  import Splitter from "$lib/components/Splitter.svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { debug } from "$lib/debug/debugger.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import NewDialog from "$lib/components/NewDialog.svelte";
  import ContextMenu from "$lib/components/ContextMenu.svelte";
  import WelcomeDialog from "$lib/components/WelcomeDialog.svelte";
  import PreferencesDialog from "$lib/components/PreferencesDialog.svelte";
  import ProjectSettingsDialog from "$lib/components/ProjectSettingsDialog.svelte";
  import { onMount } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { confirm } from "$lib/confirm.svelte";
  import { handleShortcut } from "$lib/shortcuts";
  import { showEditorMenu } from "$lib/editor/editorMenu";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { build } from "$lib/build/build.svelte";
  import { project } from "$lib/project/project.svelte";
  import { settings, PANEL_SIZES, type PanelSize } from "$lib/settings/settings.svelte";
  import { loadUserExtensions } from "$lib/settings/extensions";
  import { languageServer, uriToPath } from "$lib/editor/languageServer.svelte";
  import { samePath } from "$lib/editor/workspace.svelte";
  import { joinPath, parentDir } from "$lib/project/project.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { tempDir } from "@tauri-apps/api/path";

  import { updates } from "$lib/updates.svelte";
  import { exam } from "$lib/exam/exam.svelte";
  import ExamStart from "$lib/components/ExamStart.svelte";
  import ExamFinishDialog from "$lib/components/ExamFinishDialog.svelte";
  import GradingPanel from "$lib/components/GradingPanel.svelte";
  import ConfirmDialog from "$lib/components/ConfirmDialog.svelte";
  import { grading } from "$lib/exam/grading.svelte";
  import ExamPrepareDialog from "$lib/components/ExamPrepareDialog.svelte";
  import ExamReviewDialog from "$lib/components/ExamReviewDialog.svelte";

  let tempFolder: string | null = null;
  const UPDATE_CHECK_DELAY_MS = 5000;

  // A new file is most likely part of the open project.
  workspace.suggestSavePath = (name) => (project.current ? joinPath(project.targetDir, name) : null);

  languageServer.setHost({
    getDoc: (uri) => workspace.textOf(uriToPath(uri)),
    getView: (uri) => workspace.viewOf(uriToPath(uri)),
    applyUpdate: (uri, update) => workspace.applyToFile(uriToPath(uri), update),
    display: async (uri) => ((await workspace.openPath(uriToPath(uri))) ? workspace.viewOf(uriToPath(uri)) : null),
    showDiagnostics: (path, diagnostics) => workspace.showLiveDiagnostics(path, diagnostics),
    reattach: () => workspace.reattachLanguageServer(),
    untitledFolder: () => project.current?.root ?? tempFolder,
    isProject: (root) => !!project.current && samePath(root, project.current.root),
    rootFor: (path) => (project.current && project.contains(path) ? project.current.root : parentDir(path)),
    compileCommandsFor: async (root) =>
      project.current && samePath(root, project.current.root)
        ? invoke<string>("compile_commands", { file: project.current.file })
        : null,
  });

  // The webview's own menu (reload, inspect...) makes no sense in an app. The editor and text
  // fields keep it for now, for copy and paste.
  function onContextMenu(event: MouseEvent) {
    const target = event.target as HTMLElement;
    if (target.closest(".cm-editor")) showEditorMenu(event);
    else if (!target.closest("input, textarea")) event.preventDefault();
  }

  // On Windows the wheel button starts WebView2's autoscroll, which swallows the click (no closing
  // tabs with it) and the next one too.
  function preventAutoscroll(event: MouseEvent) {
    if (event.button === 1) event.preventDefault();
  }

  /** User themes and languages first, so the saved choice can point at one of them. */
  /** Fades out the loading screen from app.html once the saved theme is applied. */
  function hideLoadingScreen() {
    const boot = document.getElementById("boot");
    if (!boot) return;
    boot.classList.add("done");
    setTimeout(() => boot.remove(), 200);
  }

  async function start() {
    const temp = isTauri() ? tempDir().catch(() => null) : null;
    try {
      settings.configFolder = await loadUserExtensions();
    } catch (error) {
      console.warn("Couldn't load user themes and languages:", error);
    }
    try {
      await settings.load(); // the chosen compiler is known after this
    } finally {
      hideLoadingScreen();
    }
    // The loading screen doesn't wait for these: they run the compiler, slow to start on Windows.
    const detecting = languageServer.detect().then(() => workspace.reattachLanguageServer());
    if (isTauri()) build.detectCompiler();
    tempFolder = await temp;
    // Opened as an exam: the start screen decides what opens, and nothing else does.
    if (await exam.detect()) return;
    project.pruneRecent();
    await detecting; // a file opened meanwhile got clangd once it was known
    // A file opened with a double click wins over the last project.
    const launched = isTauri() ? await invoke<string[]>("launch_paths").catch(() => []) : [];
    const last = settings.values.lastProject;
    if (launched.length > 0) await project.openPaths(launched);
    else if (last && !(await project.open(last, { quiet: true }))) settings.set("lastProject", null);
    compilers.search(); // not awaited: the wizard and Preferences show them when they arrive
    // A few seconds later, so checking doesn't compete with opening the project.
    if (settings.values.checkUpdates && settings.selfUpdates) setTimeout(() => updates.check({ announce: true }), UPDATE_CHECK_DELAY_MS);
  }

  /** Ctrl + wheel zooms the code. A touchpad sends many tiny deltas, so they add up to a step. */
  const WHEEL_STEP = 60;
  let wheelTotal = 0;
  function onWheel(event: WheelEvent) {
    if (!(event.ctrlKey || event.metaKey)) return;
    event.preventDefault(); // otherwise the webview zooms the whole page
    wheelTotal += event.deltaY;
    if (Math.abs(wheelTotal) < WHEEL_STEP) return;
    settings.zoom(wheelTotal < 0 ? 1 : -1);
    wheelTotal = 0;
  }

  /** Closing by accident mid-exam costs the student time, though the exam can go on later. */
  function confirmLeavingExam(): Promise<boolean> {
    const t = i18n.t.exam;
    return confirm.ask({ title: t.closeTitle, message: t.closeMessage, ok: t.closeOk, cancel: t.closeCancel });
  }

  onMount(() => {
    // Not passive: preventDefault has to work.
    window.addEventListener("wheel", onWheel, { passive: false });
    start();
    if (!isTauri()) return () => window.removeEventListener("wheel", onWheel);
    const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
      if (exam.active && !exam.finished && !(await confirmLeavingExam())) event.preventDefault();
      else if (!(await workspace.confirmQuit())) event.preventDefault();
      else {
        await debug.stop(); // gdb and the program it runs would outlive cbit
        await exam.suspend();
      }
    });
    // Files dropped from the file manager open like with Open.
    const unlistenDrop = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "drop") project.openPaths(event.payload.paths);
    });
    return () => {
      window.removeEventListener("wheel", onWheel);
      unlisten.then((stop) => stop());
      unlistenDrop.then((stop) => stop());
    };
  });
</script>

<!-- Files may have been added or removed outside cbit while it was in the background. -->
<svelte:window
  onkeydown={handleShortcut}
  onfocus={() => project.refresh()}
  oncontextmenu={onContextMenu}
  onmousedown={preventAutoscroll}
/>

{#snippet splitter(key: PanelSize, edge: "left" | "right" | "top", label: string)}
  <Splitter
    {edge}
    {label}
    value={settings.values[key]}
    min={PANEL_SIZES[key].min}
    max={PANEL_SIZES[key].max}
    defaultValue={PANEL_SIZES[key].default}
    onresize={(size) => (settings.values[key] = size)}
    oncommit={(size) => settings.set(key, size)}
  />
{/snippet}

<div
  class="app"
  class:debugging={debug.active}
  class:presenting={presentation.active}
  class:grading={grading.active}
  style:--sidebar-width="{settings.values.sidebarWidth}px"
  style:--bottom-height="{settings.values.bottomHeight}px"
  style:--debug-width="{settings.values.debugWidth}px"
  style:--grading-width="{settings.values.gradingWidth}px"
>
  <div class="area-toolbar"><Toolbar /></div>
  <div class="area-sidebar">
    <Sidebar />
    {@render splitter("sidebarWidth", "right", i18n.t.splitter.sidebar)}
  </div>
  <div class="area-editor"><EditorArea /></div>
  {#if debug.active}
    <div class="area-debug">
      <DebugPanel />
      {@render splitter("debugWidth", "left", i18n.t.splitter.debug)}
    </div>
  {/if}
  {#if grading.active}
    <div class="area-grading">
      <GradingPanel />
      {@render splitter("gradingWidth", "left", i18n.t.splitter.grading)}
    </div>
  {/if}
  <div class="area-bottom">
    <BottomPanel />
    {@render splitter("bottomHeight", "top", i18n.t.splitter.bottom)}
  </div>
  <div class="area-status"><StatusBar /></div>
</div>

<NewDialog />
<ContextMenu />
<WelcomeDialog />
<PreferencesDialog />
<ProjectSettingsDialog />
<UpdateToast />
<NoticeToast />
<ImportDialog />
<ConfirmDialog />
<ExamFinishDialog />
<ExamPrepareDialog />
<ExamReviewDialog />
{#if (exam.info || exam.error) && !exam.active && !exam.finished}
  <ExamStart />
{/if}

<style>
  .app {
    /* The saved sizes may not fit a smaller window: the editor always keeps some room. */
    --sidebar: min(var(--sidebar-width), 40vw);
    --bottom: min(var(--bottom-height), 60vh);
    --debug: min(var(--debug-width), 45vw);
    --grading: min(var(--grading-width), 50vw);
    display: grid;
    grid-template-areas:
      "toolbar toolbar"
      "sidebar editor"
      "sidebar bottom"
      "status  status";
    grid-template-columns: var(--sidebar) 1fr;
    grid-template-rows: auto 1fr var(--bottom) 26px;
    gap: var(--gap);
    height: 100vh;
    padding: var(--gap) var(--gap) 2px;
  }

  /* While debugging, variables and the call stack sit right of the editor; the terminal below
     stays visible, since the program may be waiting for input. */
  .app.debugging {
    grid-template-areas:
      "toolbar toolbar toolbar"
      "sidebar editor  debug"
      "sidebar bottom  bottom"
      "status  status  status";
    grid-template-columns: var(--sidebar) 1fr var(--debug);
  }

  /* Presenting: the code gets the width the project tree had. */
  .app.presenting {
    grid-template-areas:
      "toolbar"
      "editor"
      "bottom"
      "status";
    grid-template-columns: 1fr;
  }

  .app.presenting.debugging {
    grid-template-areas:
      "toolbar toolbar"
      "editor  debug"
      "bottom  bottom"
      "status  status";
    grid-template-columns: 1fr var(--debug);
  }

  /* Grading: the deliveries run the whole height on the right, beside the code and the terminal. */
  .app.grading {
    grid-template-areas:
      "toolbar toolbar toolbar"
      "sidebar editor  grading"
      "sidebar bottom  grading"
      "status  status  status";
    grid-template-columns: var(--sidebar) 1fr var(--grading);
  }

  .app.grading.debugging {
    grid-template-areas:
      "toolbar toolbar toolbar toolbar"
      "sidebar editor  debug   grading"
      "sidebar bottom  bottom  grading"
      "status  status  status  status";
    grid-template-columns: var(--sidebar) 1fr var(--debug) var(--grading);
  }

  .app.grading.presenting {
    grid-template-areas:
      "toolbar toolbar"
      "editor  grading"
      "bottom  grading"
      "status  status";
    grid-template-columns: 1fr var(--grading);
  }

  .app.grading.presenting.debugging {
    grid-template-areas:
      "toolbar toolbar toolbar"
      "editor  debug   grading"
      "bottom  bottom  grading"
      "status  status  status";
    grid-template-columns: 1fr var(--debug) var(--grading);
  }

  .app.presenting .area-sidebar {
    display: none;
  }

  .area-toolbar { grid-area: toolbar; }
  .area-debug   { grid-area: debug; }
  .area-grading { grid-area: grading; }
  .area-sidebar { grid-area: sidebar; }
  .area-editor  { grid-area: editor; }
  .area-bottom  { grid-area: bottom; }
  .area-status  { grid-area: status; }

  /* Grid cells won't shrink below their content by default; this lets inner panels scroll. */
  .app > div {
    position: relative;
    min-height: 0;
    min-width: 0;
  }
</style>
