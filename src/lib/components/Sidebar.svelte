<script lang="ts">
  import { ChevronDown, FilePlus, FolderOpen, FolderPlus } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { settings } from "$lib/settings/settings.svelte";
  import { parentDir, project } from "$lib/project/project.svelte";
  import { treeDrag } from "$lib/project/treeDrag.svelte";
  import { newDialog } from "$lib/project/newDialog.svelte";
  import { projectSettings } from "$lib/project/projectSettings.svelte";
  import { contextMenu } from "$lib/contextMenu.svelte";
  import { samePath, workspace } from "$lib/editor/workspace.svelte";
  import FileTree from "./FileTree.svelte";

  const t = $derived(i18n.t.sidebar);

  /** "/home/ana/facu/tp1/tp1.cbit" -> "tp1" */
  function projectName(file: string) {
    return (file.split(/[\\/]/).pop() ?? file).replace(/\.cbit$/i, "");
  }

  /** Two projects with the same name tell apart by the folder they're in: "pila (01-normal)". */
  function menuName(file: string, all: string[]) {
    const name = projectName(file);
    if (all.filter((other) => projectName(other) === name).length < 2) return name;
    const folders = file.split(/[\\/]/);
    return `${name} (${folders.at(-3) ?? ""})`;
  }

  function openProjectMenu(event: MouseEvent) {
    if (settings.examLocked) {
      contextMenu.show(event, [{ label: t.projectSettings, run: () => projectSettings.show() }]);
      return;
    }
    const others = settings.values.recentProjects.filter((file) => !samePath(file, project.current!.file));
    contextMenu.show(event, [
      ...others.map((file) => ({ label: menuName(file, settings.values.recentProjects), run: () => project.open(file) })),
      ...(others.length > 0 ? ["separator" as const] : []),
      { label: t.openProject, run: () => project.openDialog(true) },
      { label: t.newProject, run: () => newDialog.show("project") },
      "separator",
      { label: t.projectSettings, run: () => projectSettings.show() },
      { label: t.exportZip, run: () => project.exportZip() },
      { label: t.showInFileManager, run: () => revealItemInDir(project.current!.file) },
      { label: t.closeProject, run: () => project.close() },
    ]);
  }

  // Follow the editor: switching tabs selects that file in the tree.
  $effect(() => {
    const path = workspace.active?.path;
    if (path && project.contains(path)) project.reveal(path);
  });

  /** Clicking the empty part of the tree selects the root, so new files go there. */
  function onTreeClick(event: MouseEvent) {
    if (event.target === event.currentTarget) project.selected = null;
  }

  function openRootMenu(event: MouseEvent) {
    if (event.target !== event.currentTarget) return;
    project.selected = null;
    contextMenu.show(event, [
      { label: t.newFile, run: () => project.startCreating("file") },
      { label: t.newFolder, run: () => project.startCreating("folder") },
      ...(project.clipboard ? [{ label: t.paste, shortcut: "Ctrl+V", run: () => project.paste() }] : []),
    ]);
  }

  /** Moves the focus (and the selection) to another row of the tree. */
  function focusRow(row: HTMLElement | undefined) {
    if (!row) return;
    row.focus();
    project.select(row.dataset.path!, row.dataset.dir === "true");
  }

  /** File-manager keys, only while the focus is on a row of the tree (so the editor keeps Ctrl+C). */
  function onTreeKeydown(event: KeyboardEvent) {
    const row = (event.target as HTMLElement).closest<HTMLElement>("[data-path]");
    if (!row || project.renaming || project.creating) return;
    const path = row.dataset.path!;
    const isDir = row.dataset.dir === "true";
    project.select(path, isDir);

    const rows = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[data-path]")];
    const index = rows.indexOf(row);
    const ctrl = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();

    if (key === "arrowdown") focusRow(rows[index + 1]);
    else if (key === "arrowup") focusRow(rows[index - 1]);
    else if (key === "arrowright" && isDir) {
      if (project.expanded.has(path)) focusRow(rows[index + 1]);
      else project.expanded.add(path);
    } else if (key === "arrowleft") {
      if (isDir && project.expanded.has(path)) project.expanded.delete(path);
      else focusRow(rows.find((r) => r.dataset.path === parentDir(path)));
    } else if (key === "enter") {
      if (isDir) project.toggle(path);
      else project.openFromTree(path, { focus: true }); // Enter means "start editing"
    } else if (ctrl && key === "x") project.cut(path);
    else if (ctrl && key === "c") project.copy(path);
    else if (ctrl && key === "v") project.paste();
    else if (!ctrl && key === "f2") project.renaming = path;
    else if (!ctrl && key === "delete") project.remove(path);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window onpointermove={(e) => treeDrag.move(e)} onpointerup={() => treeDrag.release()} />

<nav class="sidebar" aria-label={project.current?.name ?? t.noProject}>
  {#if project.current}
    <div class="header">
      <button
        class="project"
        title={project.current.root}
        aria-haspopup="menu"
        aria-label="{project.current.name}: {t.projectMenu}"
        onclick={openProjectMenu}
      >
        <span class="project-name">{project.current.name}</span>
        <ChevronDown size={14} />
      </button>
      <button class="icon" title={t.newFile} aria-label={t.newFile} onclick={() => project.startCreating("file")}>
        <FilePlus size={16} strokeWidth={1.75} />
      </button>
      <button
        class="icon"
        title={t.newFolder}
        aria-label={t.newFolder}
        onclick={() => project.startCreating("folder")}
      >
        <FolderPlus size={16} strokeWidth={1.75} />
      </button>
    </div>

    <div
      class="tree"
      class:drop-target={treeDrag.target === project.current.root}
      role="presentation"
      data-drop={project.current.root}
      onclick={onTreeClick}
      onkeydown={onTreeKeydown}
      oncontextmenu={openRootMenu}
    >
      <FileTree entries={project.tree} dir={project.current.root} />
    </div>
  {:else}
    <div class="empty">
      <p>{t.noProject}</p>
      <button class="action" onclick={() => newDialog.show("project")}>
        <FolderPlus size={16} strokeWidth={1.75} />
        {t.newProject}
      </button>
      <button class="action" onclick={() => project.openDialog(true)}>
        <FolderOpen size={16} strokeWidth={1.75} />
        {t.openProject}
      </button>

    </div>
  {/if}
</nav>

{#if treeDrag.active && treeDrag.source}
  <div class="ghost" style:left="{treeDrag.x + 14}px" style:top="{treeDrag.y + 10}px" aria-hidden="true">
    {treeDrag.source.name}
  </div>
{/if}

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 2px 0 6px 8px;
  }

  .project {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 4px;
    min-width: 0;
    margin-left: -6px;
    padding: 3px 6px;
    font-weight: 600;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .project:hover {
    background: var(--hover);
  }

  .project :global(svg) {
    flex-shrink: 0;
    color: var(--text-muted);
  }

  .project-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }


  .icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    flex-shrink: 0;
    color: var(--text-muted);
    border-radius: var(--radius-control);
  }

  .icon:hover {
    color: var(--text);
    background: var(--hover);
  }

  .tree {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border: 1px solid transparent;
    border-radius: var(--radius-control);
  }

  .tree.drop-target {
    border-color: var(--focus);
  }

  .ghost {
    position: fixed;
    z-index: 100;
    padding: 3px 8px;
    color: var(--text);
    pointer-events: none;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  }

  .empty {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 0;
  }

  .empty p {
    margin: 0 8px 8px;
    color: var(--text-muted);
  }

  .action {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .action:hover {
    background: var(--hover);
  }
</style>
