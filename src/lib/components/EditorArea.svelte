<script lang="ts">
  import { FilePlus, FolderOpen, X } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { project } from "$lib/project/project.svelte";
  import { newDialog } from "$lib/project/newDialog.svelte";
  import CodeEditor from "./CodeEditor.svelte";
  import FileViewer from "./viewer/FileViewer.svelte";
  import ErrorPopup from "./ErrorPopup.svelte";
  import RecentProjects from "./RecentProjects.svelte";
  import { settings } from "$lib/settings/settings.svelte";

  function closeOnMiddleClick(event: MouseEvent, id: number) {
    if (event.button === 1) workspace.close(id);
  }

  // Tabs are reordered with pointer events: HTML5 drag and drop clashes with Tauri's file drop.
  const DRAG_THRESHOLD = 5;
  let tabList = $state<HTMLDivElement>();
  let drag = $state<{ id: number; startX: number; moved: boolean } | null>(null);

  // Like browsers and VS Code, a tab activates on press, so a dragged tab is always the active one.
  function onPointerDown(event: PointerEvent, id: number) {
    if (event.button !== 0 || (event.target as HTMLElement).closest(".close")) return;
    event.preventDefault(); // no text selection while dragging
    workspace.activate(id);
    drag = { id, startX: event.clientX, moved: false };
  }

  function onPointerMove(event: PointerEvent) {
    if (!drag || !tabList) return;
    if (!drag.moved && Math.abs(event.clientX - drag.startX) < DRAG_THRESHOLD) return;
    drag.moved = true;

    // The dragged tab goes after every other tab whose middle is left of the pointer.
    // Tabs are matched by id: right after a move, the DOM can still show the old order.
    const others = [...tabList.querySelectorAll<HTMLElement>("[role=tab]")].filter(
      (tab) => tab.dataset.id !== String(drag!.id),
    );
    const target = others.filter((tab) => {
      const rect = tab.getBoundingClientRect();
      return rect.left + rect.width / 2 < event.clientX;
    }).length;
    workspace.move(drag.id, target);
  }

  function onPointerUp() {
    drag = null;
  }
</script>

<!-- Listened on the window: reordering moves the tab's DOM node, which drops pointer capture. -->
<svelte:window onpointermove={onPointerMove} onpointerup={onPointerUp} onpointercancel={onPointerUp} />

<section class="area">
  {#if workspace.documents.length > 0}
    <div class="tabs" role="tablist" bind:this={tabList}>
      {#each workspace.documents as doc (doc.id)}
        {@const active = doc.id === workspace.activeId}
        <div
          class="tab"
          class:active
          class:dragging={drag?.moved && drag.id === doc.id}
          data-id={doc.id}
          title={doc.path ?? doc.name}
          role="tab"
          tabindex="0"
          aria-selected={active}
          onkeydown={(e) => e.key === "Enter" && workspace.activate(doc.id)}
          onauxclick={(e) => closeOnMiddleClick(e, doc.id)}
          onpointerdown={(e) => onPointerDown(e, doc.id)}
        >
          {doc.name}
          <button
            class="close"
            class:dirty={doc.dirty}
            tabindex={active ? 0 : -1}
            title={doc.dirty ? i18n.t.editor.unsaved : i18n.t.editor.close}
            aria-label={i18n.t.editor.close}
            onclick={(e) => {
              e.stopPropagation();
              workspace.close(doc.id);
            }}
          >
            <span class="dot"></span>
            <X size={15} strokeWidth={2.25} />
          </button>
        </div>
      {/each}
    </div>
  {/if}

  <div class="sheet">
    <!-- Always mounted so the EditorView survives when every tab is closed. -->
    <div class="editor" class:hidden={workspace.activeId === null || !!workspace.active?.viewer}>
      <CodeEditor />
    </div>
    {#each workspace.documents.filter((d) => d.viewer) as doc (doc.id)}
      <FileViewer {doc} active={doc.id === workspace.activeId} />
    {/each}
    <ErrorPopup />

    {#if workspace.activeId === null}
      <div class="empty">
        <p>{i18n.t.editor.emptyTitle}</p>
        <button class="action" onclick={() => newDialog.show()}>
          <FilePlus size={17} strokeWidth={1.75} />
          {i18n.t.editor.newFile}
          <kbd>Ctrl+N</kbd>
        </button>
        <!-- During an exam nothing outside its project opens. -->
        {#if !settings.examLocked}
          <button class="action" onclick={() => project.openDialog()}>
            <FolderOpen size={17} strokeWidth={1.75} />
            {i18n.t.editor.openFile}
            <kbd>Ctrl+O</kbd>
          </button>
          <RecentProjects />
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .area {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  /* Tabs sit on the desk; the active one shares the sheet's color, like a folder tab. */
  .tabs {
    display: flex;
    gap: 2px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tab {
    position: relative;
    top: 1px; /* overlap the sheet's top border so the active tab merges into it */
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px 7px 14px;
    color: var(--text-muted);
    white-space: nowrap;
    user-select: none;
    touch-action: none;
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    cursor: pointer;
  }

  .tab:hover {
    color: var(--text);
  }

  .tab.active {
    color: var(--text);
    background: var(--surface);
    border-color: var(--border);
  }

  /* Lifted above its neighbors while it moves. */
  .tab.dragging {
    z-index: 1;
    cursor: grabbing;
    box-shadow: 0 -2px 10px rgba(0, 0, 0, 0.25);
  }

  /* Only the active tab can be closed by clicking: clicking a background tab always opens it.
     Background tabs still show the unsaved dot, and close with a middle click. */
  .tab:not(.active) .close {
    pointer-events: none;
  }

  .tab:not(.active) .close:not(.dirty) {
    visibility: hidden;
  }

  .close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    color: var(--text-muted);
    border-radius: 4px;
  }

  .close:hover {
    color: var(--text);
    background: var(--hover);
  }

  /* Like VS Code: unsaved tabs show a dot that turns into × on hover. */
  .dot {
    display: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: currentColor;
  }

  .close.dirty:not(:hover) .dot {
    display: block;
  }

  .close.dirty:not(:hover) :global(svg) {
    display: none;
  }

  .sheet {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sheet);
    overflow: hidden;
  }

  .editor {
    flex: 1;
    min-height: 0;
    user-select: text;
  }

  .hidden {
    display: none;
  }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }

  .empty p {
    margin: 0 0 12px;
    color: var(--text-muted);
    font-size: 15px;
  }

  .action {
    display: flex;
    align-items: center;
    gap: 10px;
    width: min(320px, 100%);
    padding: 8px 12px;
    border-radius: var(--radius-control);
  }

  .action:hover {
    background: var(--hover);
  }

  kbd {
    margin-left: auto;
    color: var(--text-muted);
    font-family: inherit;
    font-size: var(--text-sm);
  }
</style>
