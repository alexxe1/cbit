<script lang="ts">
  import { FilePlus, FolderOpen, X } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import CodeEditor from "./CodeEditor.svelte";

  function closeOnMiddleClick(event: MouseEvent, id: number) {
    if (event.button === 1) workspace.close(id);
  }
</script>

<section class="area">
  {#if workspace.documents.length > 0}
    <div class="tabs" role="tablist">
      {#each workspace.documents as doc (doc.id)}
        <div
          class="tab"
          class:active={doc.id === workspace.activeId}
          title={doc.path ?? doc.name}
          role="tab"
          tabindex="0"
          aria-selected={doc.id === workspace.activeId}
          onclick={() => workspace.activate(doc.id)}
          onkeydown={(e) => e.key === "Enter" && workspace.activate(doc.id)}
          onauxclick={(e) => closeOnMiddleClick(e, doc.id)}
        >
          {doc.name}
          <button
            class="close"
            class:dirty={doc.dirty}
            title={doc.dirty ? i18n.t.editor.unsaved : i18n.t.editor.close}
            aria-label={i18n.t.editor.close}
            onclick={(e) => {
              e.stopPropagation();
              workspace.close(doc.id);
            }}
          >
            <span class="dot"></span>
            <X size={13} />
          </button>
        </div>
      {/each}
    </div>
  {/if}

  <div class="sheet">
    <!-- Always mounted so the EditorView survives when every tab is closed. -->
    <div class="editor" class:hidden={workspace.activeId === null}>
      <CodeEditor />
    </div>

    {#if workspace.activeId === null}
      <div class="empty">
        <p>{i18n.t.editor.emptyTitle}</p>
        <button class="action" onclick={() => workspace.newFile()}>
          <FilePlus size={17} strokeWidth={1.75} />
          {i18n.t.editor.newFile}
          <kbd>Ctrl+N</kbd>
        </button>
        <button class="action" onclick={() => workspace.openFile()}>
          <FolderOpen size={17} strokeWidth={1.75} />
          {i18n.t.editor.openFile}
          <kbd>Ctrl+O</kbd>
        </button>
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
    gap: 6px;
    padding: 7px 8px 7px 14px;
    color: var(--text-muted);
    white-space: nowrap;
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
    width: 230px;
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
