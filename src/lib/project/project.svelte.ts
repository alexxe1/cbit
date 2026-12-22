import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { message } from "@tauri-apps/plugin-dialog";
import { pickFiles, pickFolder, pickSavePath } from "$lib/fileDialogs";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { notice } from "$lib/notice.svelte";
import { importDialog } from "./importDialog.svelte";
import { tick } from "svelte";
import { SvelteSet } from "svelte/reactivity";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { isWithinPath as isWithin, samePath, workspace } from "$lib/editor/workspace.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { languageServer } from "$lib/editor/languageServer.svelte";

export type Project = { file: string; root: string; name: string };

const MAX_RECENT = 8;
export type Entry = { name: string; path: string; isDir: boolean; children: Entry[] };

export function joinPath(dir: string, name: string): string {
  const separator = dir.includes("\\") && !dir.includes("/") ? "\\" : "/";
  return dir.endsWith(separator) ? dir + name : dir + separator + name;
}

export function parentDir(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")));
}

function baseName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

async function showError(text: string, error: unknown) {
  await message(`${text}\n\n${error}`, { kind: "error", title: "cbit" });
}

class ProjectState {
  current = $state.raw<Project | null>(null);
  /** A mode that owns the open project (grading) may refuse to let another one in. */
  beforeOpen: ((file: string) => Promise<boolean>) | null = null;
  tree = $state.raw<Entry[]>([]);
  /** Paths of the folders open in the tree. */
  expanded = new SvelteSet<string>();
  /** The file or folder last clicked in the tree. */
  selected = $state.raw<{ path: string; isDir: boolean } | null>(null);
  /** What the inline input in the tree is doing, if it's showing. */
  creating = $state<"file" | "folder" | null>(null);
  renaming = $state<string | null>(null);
  /** Cut or copied in the tree, waiting to be pasted. */
  clipboard = $state.raw<{ path: string; mode: "cut" | "copy" } | null>(null);

  /** Its tabs are about to close (another project opens, or this one closes): the debugger stops
   * and the last build is forgotten. */
  onUnload: (() => Promise<void>) | null = null;
  /** A file or folder went to the trash. */
  onRemoved: ((path: string) => Promise<void>) | null = null;

  /** New files and folders go in the selected folder, next to the selected file, or in the root. */
  targetDir = $derived.by(() => {
    if (!this.current) return "";
    if (!this.selected) return this.current.root;
    return this.selected.isDir ? this.selected.path : parentDir(this.selected.path);
  });

  /**
   * Shows the open dialog. Projects (.cbit, a Code::Blocks .cbp or a .zip to unpack) open as the
   * project, anything else in a tab.
   */
  async openDialog(projectsOnly = false) {
    if (settings.examLocked) return;
    const t = i18n.t.dialogs;
    const projects = { name: t.cbitProjects, extensions: ["cbit"] };
    const imports = { name: t.importable, extensions: ["zip", "cbp"] };
    const sources = { name: t.cFiles, extensions: ["c", "h", "cpp", "hpp", "cc"] };
    const exams = { name: t.examFiles, extensions: ["cbitexam", "cbitgrade"] };
    const documents = { name: t.documents, extensions: ["pdf", "md", "markdown", "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"] };
    const filters = projectsOnly
      ? [
          { name: t.allProjects, extensions: ["cbit", ...imports.extensions, ...exams.extensions] },
          projects,
          imports,
          exams,
        ]
      : [
          {
            name: t.projectsAndFiles,
            extensions: ["cbit", ...imports.extensions, ...sources.extensions, ...exams.extensions, ...documents.extensions],
          },
          projects,
          imports,
          sources,
          documents,
          exams,
          { name: t.allFiles, extensions: ["*"] },
        ];

    await this.openPaths(await pickFiles({ multiple: !projectsOnly, filters }));
  }

  /** Paths picked in Open, dropped on the window or given when cbit starts (double click). */
  async openPaths(paths: string[]) {
    if (settings.examLocked || paths.length === 0) return;
    const gradingFile = paths.find((p) => /\.cbitgrade$/i.test(p));
    if (gradingFile) {
      const { grading } = await import("$lib/exam/grading.svelte");
      await grading.open(gradingFile);
      return;
    }
    const examFile = paths.find((p) => /\.cbitexam$/i.test(p));
    if (examFile) {
      // Imported here to avoid a cycle: the exam module opens projects.
      const { exam } = await import("$lib/exam/exam.svelte");
      await exam.openFile(examFile);
      return;
    }

    const projectFile = paths.find((p) => /\.(cbit|cbp|zip)$/i.test(p));
    if (projectFile) await this.openAny(projectFile);
    for (const path of paths.filter((p) => p !== projectFile)) {
      await workspace.openPath(path);
    }
  }

  /** Opens a .cbit; a .cbp gets a .cbit next to it, and a .zip is unpacked where the user picks. */
  private async openAny(path: string) {
    const lower = path.toLowerCase();
    if (lower.endsWith(".cbit")) {
      await this.open(path);
      return;
    }
    try {
      let file: string;
      if (lower.endsWith(".zip")) {
        const t = i18n.t.dialogs;
        if (!(await importDialog.ask(baseName(path)))) return;
        const parent = await pickFolder(parentDir(path), { title: t.importFolderTitle, acceptLabel: t.saveHere });
        if (!parent) return;
        file = await invoke<string>("import_zip_project", {
          archive: path,
          parent,
          cStandard: settings.values.cStandard,
        });
      } else {
        file = await invoke<string>("import_codeblocks_project", { file: path });
      }
      await this.open(file);
    } catch (error) {
      const t = i18n.t.dialogs;
      const reason = t.importErrors[String(error) as keyof typeof t.importErrors] ?? error;
      await showError(format(t.importError, { name: baseName(path) }), reason);
    }
  }

  /** Saves the project's files, then packs the folder (without bin/) into a .zip. */
  async exportZip() {
    const current = this.current;
    if (!current) return;
    if (!(await workspace.saveAll((path) => this.contains(path)))) return;
    const t = i18n.t.dialogs;
    const folder = baseName(current.root);
    const dest = await pickSavePath(joinPath(parentDir(current.root), `${folder}.zip`), [
      { name: t.zipArchives, extensions: ["zip"] },
    ]);
    if (!dest) return;
    try {
      await invoke("export_project", { file: current.file, dest });
    } catch (error) {
      await showError(format(t.exportError, { name: current.name }), error);
      return;
    }
    notice.show(format(t.exported, { name: baseName(dest) }), {
      label: t.showInFolder,
      run: () => revealItemInDir(dest),
    });
  }

  /**
   * Opens a project, closing the tabs of the previous one. Returns false if cancelled or failed.
   * `quiet` skips the error dialog (reopening the last project when it no longer exists).
   * `remember`: false keeps it out of the recent projects (an exam's project).
   */
  /** `delivery`: a student's delivery being graded, which carries its exam along but isn't one. */
  async open(file: string, { quiet = false, remember = true, delivery = false } = {}): Promise<boolean> {
    if (this.beforeOpen && !(await this.beforeOpen(file))) return false;
    // A project whose exam is on opens as the exam, never in normal mode.
    if (!settings.examLocked && !delivery && isTauri()) {
      const examFile = await invoke<string | null>("exam_for_project", { projectFile: file }).catch(() => null);
      if (examFile) {
        const { exam } = await import("$lib/exam/exam.svelte");
        await exam.openFile(examFile);
        return false;
      }
    }
    let project: Project;
    try {
      project = await invoke<Project>("open_project", { file });
    } catch (error) {
      if (!quiet) await showError(format(i18n.t.dialogs.openProjectError, { name: baseName(file) }), error);
      await this.pruneRecent(); // it may have been a recent project that's gone
      return false;
    }
    if (!(await workspace.closeAll())) return false;
    await this.onUnload?.();

    this.current = project;
    if (remember) {
      settings.set("lastProject", project.file);
      this.rememberRecent(project.file);
    }
    this.expanded.clear();
    this.selected = null;
    await this.refresh();
    this.watch(project.root);

    const main = this.tree.find((e) => !e.isDir && (e.name === "main.c" || e.name === "main.cpp"));
    if (main) await workspace.openPath(main.path);
    return true;
  }

  /** Returns an error code for the wizard to show, or null on success. */
  async create(parent: string, name: string, cpp: boolean): Promise<string | null> {
    try {
      const project = await invoke<Project>("create_project", { parent, name, cpp, cStandard: settings.values.cStandard });
      await this.open(project.file);
      return null;
    } catch (error) {
      return String(error);
    }
  }

  /** Closes the project and its tabs. Returns false if the user cancels (unsaved changes). */
  async close(): Promise<boolean> {
    if (!(await workspace.closeAll())) return false;
    await this.onUnload?.();
    this.current = null;
    this.tree = [];
    this.selected = null;
    this.clipboard = null;
    settings.set("lastProject", null);
    languageServer.stop();
    invoke("unwatch_project");
    return true;
  }

  private listening = false;
  private refreshTimer: ReturnType<typeof setTimeout> | undefined;

  /** Files changed outside cbit: refresh the tree once things settle (a copy is many events). */
  private async watch(root: string) {
    if (!isTauri()) return;
    if (!this.listening) {
      this.listening = true;
      await listen("project://changed", () => {
        clearTimeout(this.refreshTimer);
        this.refreshTimer = setTimeout(() => this.refresh(), 150);
      });
    }
    await invoke("watch_project", { root }).catch((error) => console.warn("Can't watch the project:", error));
  }

  private rememberRecent(file: string) {
    const others = settings.values.recentProjects.filter((p) => !samePath(p, file));
    settings.set("recentProjects", [file, ...others].slice(0, MAX_RECENT));
  }

  forgetRecent(file: string) {
    settings.set(
      "recentProjects",
      settings.values.recentProjects.filter((p) => !samePath(p, file)),
    );
  }

  /** Drops recent projects whose .cbit file no longer exists (moved or deleted). */
  async pruneRecent() {
    if (!isTauri()) return;
    const recent = settings.values.recentProjects;
    const existing = await invoke<string[]>("existing_files", { paths: recent });
    if (existing.length !== recent.length) settings.set("recentProjects", existing);
  }

  async refresh() {
    if (!this.current || !isTauri()) return;
    this.tree = await invoke<Entry[]>("list_project_files", { root: this.current.root });
  }

  select(path: string, isDir: boolean) {
    this.selected = { path, isDir };
  }

  /** Selects a file and unfolds the folders above it so it's visible. */
  reveal(path: string) {
    if (!this.current) return;
    this.select(path, false);
    for (let dir = parentDir(path); dir.length > this.current.root.length; dir = parentDir(dir)) {
      this.expanded.add(dir);
    }
  }

  /**
   * Gives the keyboard focus back to a row of the tree once it's redrawn. Needed after the
   * inline name input closes: the focused element disappears and the tree stops responding.
   */
  async focusRow(path: string | null) {
    await tick();
    const rows = [...document.querySelectorAll<HTMLElement>(".tree [data-path]")];
    const row = rows.find((r) => path !== null && samePath(r.dataset.path!, path)) ?? rows[0];
    row?.focus();
  }

  /** Closes the inline name input without creating or renaming anything. */
  cancelInput() {
    const path = this.renaming ?? this.selected?.path ?? null;
    this.renaming = null;
    this.creating = null;
    this.focusRow(path);
  }

  /** Shows the inline name input inside the target folder. */
  startCreating(kind: "file" | "folder") {
    this.renaming = null;
    if (this.current && !samePath(this.targetDir, this.current.root)) this.expanded.add(this.targetDir);
    this.creating = kind;
  }

  /** For a name typed without extension: .cpp in a C++-only project, .c otherwise. */
  private sourceExtension(): string {
    const has = (entries: Entry[], extension: RegExp): boolean =>
      entries.some((entry) => (entry.isDir ? has(entry.children, extension) : extension.test(entry.name)));
    const cpp = has(this.tree, /\.(cc|cpp|cxx|c\+\+)$/i);
    return cpp && !has(this.tree, /\.c$/i) ? ".cpp" : ".c";
  }

  /** Creates a file or folder in the target folder. Returns an error code, or null on success. */
  async createEntry(name: string): Promise<string | null> {
    const kind = this.creating;
    if (!kind) return null;
    if (kind === "file" && !name.includes(".")) name += this.sourceExtension();
    const path = joinPath(this.targetDir, name);

    try {
      await invoke(kind === "file" ? "create_text_file" : "create_directory", { path });
    } catch (error) {
      return String(error);
    }
    this.creating = null;
    if (kind === "folder") this.expanded.add(path);
    this.select(path, kind === "folder");
    await this.refresh();
    if (kind === "file") await workspace.openPath(path); // a new file is for typing in
    else await this.focusRow(path);
    return null;
  }

  /** Returns an error code, or null on success. */
  async rename(path: string, newName: string): Promise<string | null> {
    let newPath: string;
    try {
      newPath = await invoke<string>("rename_path", { path, newName });
    } catch (error) {
      return String(error);
    }
    this.renaming = null;
    this.afterMove(path, newPath);
    await this.refresh();
    await this.focusRow(newPath);
    return null;
  }

  /** Moves a file or folder into `dir`, e.g. after dropping it there in the tree. */
  async moveInto(path: string, dir: string) {
    if (!this.canMoveInto(path, dir)) return;
    try {
      const newPath = await invoke<string>("move_path", { path, intoDir: dir });
      this.afterMove(path, newPath);
      if (this.current && !samePath(dir, this.current.root)) this.expanded.add(dir);
    } catch (error) {
      const text = format(i18n.t.dialogs.moveError, { name: baseName(path) });
      await showError(text, error === "already-exists" ? i18n.t.sidebar.nameExists : error);
    }
    await this.refresh();
  }

  cut(path: string) {
    this.clipboard = { path, mode: "cut" };
  }

  copy(path: string) {
    this.clipboard = { path, mode: "copy" };
  }

  /** Pastes into the target folder: moves what was cut, duplicates what was copied. */
  async paste() {
    const item = this.clipboard;
    if (!item) return;
    const dir = this.targetDir;

    if (item.mode === "cut") {
      this.clipboard = null;
      await this.moveInto(item.path, dir);
      return;
    }
    try {
      const newPath = await invoke<string>("copy_path", { path: item.path, intoDir: dir });
      if (this.current && !samePath(dir, this.current.root)) this.expanded.add(dir);
      this.select(newPath, this.find(item.path)?.isDir ?? false);
    } catch (error) {
      await showError(format(i18n.t.dialogs.copyError, { name: baseName(item.path) }), error);
    }
    await this.refresh();
  }

  /** False for no-op moves (same folder) and impossible ones (a folder into itself). */
  canMoveInto(path: string, dir: string): boolean {
    return !samePath(parentDir(path), dir) && !isWithin(dir, path);
  }

  /** Asks first, then sends the file or folder to the system trash. */
  async remove(path: string) {
    const t = i18n.t.dialogs;
    const answer = await message(format(t.confirmTrash, { name: baseName(path) }), {
      title: "cbit",
      kind: "warning",
      buttons: { ok: t.moveToTrash, cancel: t.cancel },
    });
    if (answer !== t.moveToTrash) return;

    try {
      await invoke("delete_to_trash", { path });
    } catch (error) {
      await showError(format(t.trashError, { name: baseName(path) }), error);
      return;
    }
    workspace.forget(path);
    await this.onRemoved?.(path);
    if (this.selected && isWithin(this.selected.path, path)) this.selected = null;
    await this.refresh();
  }

  find(path: string, entries = this.tree): Entry | undefined {
    for (const entry of entries) {
      if (samePath(entry.path, path)) return entry;
      const inside = entry.isDir ? this.find(path, entry.children) : undefined;
      if (inside) return inside;
    }
    return undefined;
  }

  contains(path: string): boolean {
    return !!this.current && isWithin(path, this.current.root);
  }

  toggle(dir: string) {
    if (this.expanded.has(dir)) this.expanded.delete(dir);
    else this.expanded.add(dir);
    this.select(dir, true);
  }

  /** Opens a file from the tree. The focus stays on the tree unless `focus` (Enter). */
  openFromTree(path: string, { focus = false } = {}) {
    this.select(path, false);
    workspace.openPath(path, { focus });
  }

  /** Keeps tabs, expanded folders and the selection pointing at moved or renamed paths. */
  private afterMove(oldPath: string, newPath: string) {
    workspace.renamePaths(oldPath, newPath);
    const moved = (p: string) => (isWithin(p, oldPath) ? newPath + p.slice(oldPath.length) : p);
    const expanded = [...this.expanded].map(moved);
    this.expanded.clear();
    expanded.forEach((p) => this.expanded.add(p));
    if (this.selected) this.selected = { ...this.selected, path: moved(this.selected.path) };
  }
}

export const project = new ProjectState();
