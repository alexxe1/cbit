<script lang="ts">
  import { ChevronRight, Folder } from "@lucide/svelte";
  import { fileIcons, fileKind } from "$lib/project/fileIcons";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { project, type Entry } from "$lib/project/project.svelte";
  import { treeDrag } from "$lib/project/treeDrag.svelte";
  import { contextMenu } from "$lib/contextMenu.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { samePath } from "$lib/editor/workspace.svelte";
  import FileTree from "./FileTree.svelte";
  import TreeNameInput from "./TreeNameInput.svelte";

  let { entries, dir, depth = 0 }: { entries: Entry[]; dir: string; depth?: number } = $props();

  const INDENT = 14;
  const PADDING = 4;
  const CHEVRON = 20; // chevron width + gap, so file icons line up with folder icons
  const fileIndent = $derived(PADDING + CHEVRON + depth * INDENT);

  function isSelected(entry: Entry) {
    return !!project.selected && samePath(project.selected.path, entry.path);
  }

  function onClick(event: MouseEvent, entry: Entry) {
    if (treeDrag.justDropped) {
      treeDrag.justDropped = false;
      return;
    }
    // WebKit doesn't focus buttons on click, and the tree's keyboard shortcuts need the focus.
    (event.currentTarget as HTMLElement).focus();
    if (entry.isDir) project.toggle(entry.path);
    else project.openFromTree(entry.path);
  }

  function openMenu(event: MouseEvent, entry: Entry) {
    const t = i18n.t.sidebar;
    project.select(entry.path, entry.isDir);
    contextMenu.show(event, [
      { label: t.newFile, run: () => project.startCreating("file") },
      { label: t.newFolder, run: () => project.startCreating("folder") },
      "separator",
      { label: t.cut, shortcut: "Ctrl+X", run: () => project.cut(entry.path) },
      { label: t.copy, shortcut: "Ctrl+C", run: () => project.copy(entry.path) },
      ...(project.clipboard ? [{ label: t.paste, shortcut: "Ctrl+V", run: () => project.paste() }] : []),
      "separator",
      ...(settings.examLocked ? [] : [{ label: t.showInFileManager, run: () => revealItemInDir(entry.path) }]),
      "separator",
      { label: t.rename, shortcut: "F2", run: () => (project.renaming = entry.path) },
      { label: t.delete, shortcut: t.deleteKey, run: () => project.remove(entry.path), danger: true },
    ]);
  }
</script>

<!-- Nested lists draw a guide line under their parent folder's chevron. -->
<ul class:nested={depth > 0} aria-label={depth === 0 ? i18n.t.sidebar.treeLabel : undefined} style:--guide-x="{PADDING + (depth - 1) * INDENT + 7}px">
  {#if project.creating && samePath(project.targetDir, dir)}
    <li>
      <TreeNameInput
        kind={project.creating}
        indent={fileIndent}
        label={project.creating === "folder" ? i18n.t.sidebar.newFolder : i18n.t.sidebar.newFile}
        onsubmit={(name) => project.createEntry(name)}
        oncancel={() => project.cancelInput()}
      />
    </li>
  {/if}

  {#each entries as entry (entry.path)}
    {@const expanded = entry.isDir && project.expanded.has(entry.path)}
    {@const kind = fileKind(entry.name)}
    {@const Icon = entry.isDir ? Folder : fileIcons[kind]}
    <li>
      {#if project.renaming === entry.path}
        <TreeNameInput
          kind={entry.isDir ? "folder" : "file"}
          initial={entry.name}
          indent={fileIndent}
          label={i18n.t.sidebar.rename}
          onsubmit={(name) => project.rename(entry.path, name)}
          oncancel={() => project.cancelInput()}
        />
      {:else}
        <button
          class="row"
          class:selected={isSelected(entry)}
          class:drop-target={entry.isDir && treeDrag.target === entry.path}
          class:drag-source={treeDrag.active && treeDrag.source?.path === entry.path}
          class:cut={project.clipboard?.mode === "cut" && project.clipboard.path === entry.path}
          data-path={entry.path}
          data-dir={entry.isDir}
          style:padding-left="{entry.isDir ? PADDING + depth * INDENT : fileIndent}px"
          title={entry.path}
          data-drop={entry.isDir ? entry.path : dir}
          aria-expanded={entry.isDir ? expanded : undefined}
          aria-current={isSelected(entry) ? "true" : undefined}
          onclick={(e) => onClick(e, entry)}
          onpointerdown={(e) => treeDrag.press(e, entry)}
          oncontextmenu={(e) => openMenu(e, entry)}
        >
          {#if entry.isDir}
            <span class="chevron" class:open={expanded}><ChevronRight size={14} /></span>
          {/if}
          <span class="icon {entry.isDir ? 'folder' : kind}"><Icon size={15} strokeWidth={1.75} /></span>
          <span class="name">{entry.name}</span>
        </button>
      {/if}
      {#if expanded}
        <FileTree entries={entry.children} dir={entry.path} depth={depth + 1} />
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    position: relative;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nested::before {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: var(--guide-x);
    border-left: 1px solid var(--border);
  }

  .row {
    position: relative; /* above the guide line */
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding-top: 5px;
    padding-bottom: 5px;
    padding-right: 8px;
    color: var(--text-muted);
    text-align: left;
    border: 1px solid transparent;
    border-radius: var(--radius-control);
    user-select: none;
  }

  .row:hover {
    color: var(--text);
    background: var(--hover);
  }

  /* The selection decides where new files go, so it has to be obvious. */
  .row.selected {
    color: var(--text);
    background: var(--active);
    border-color: var(--border);
  }

  /* Drawn inside the row: outside, the panel clips it and it overlaps the selection border. */
  .row:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
    border-color: transparent;
  }

  .row.drop-target {
    color: var(--text);
    background: var(--active);
    border-color: var(--focus);
  }

  .row.drag-source,
  .row.cut {
    opacity: 0.45;
  }

  .chevron {
    display: flex;
    width: 14px;
    transition: transform 0.12s ease;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .icon {
    display: flex;
  }

  .icon.c {
    color: var(--blue);
  }

  .icon.cpp {
    color: var(--green);
  }

  .icon.header {
    color: var(--purple);
  }

  .icon.codeblocks {
    color: var(--yellow);
  }

  .icon.pdf {
    color: var(--red);
  }

  .icon.binary {
    color: var(--syntax-number);
  }

  .icon.text,
  .icon.object,
  .icon.image,
  .icon.archive,
  .icon.other {
    color: var(--text-muted);
  }

  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
