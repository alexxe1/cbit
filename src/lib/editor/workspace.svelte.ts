import { expressionAt } from "./debugHover";
import { tick } from "svelte";
import { examErrorText } from "$lib/exam/errors";
import { formatDocument } from "@codemirror/lsp-client";
import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { pickSavePath } from "$lib/fileDialogs";
import { redo, undo } from "@codemirror/commands";
import { EditorState, type StateEffect, type Text, type TransactionSpec } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { cursor } from "./cursor.svelte";
import { createExtensions, languageServerSlot } from "./extensions";
import { setDiagnostics, type Diagnostic } from "./diagnostics";
import { breakpointLines, setDebugLine, toggleBreakpointAt } from "./breakpoints";
import { languageServer } from "./languageServer.svelte";
import { settings } from "$lib/settings/settings.svelte";

/** "utf-8", "utf-8-bom" or "windows-1252"; files are saved back with the encoding they had. */
export type Encoding = string;

export type ViewerKind = "pdf" | "markdown" | "image";

export type OpenDocument = {
  id: number;
  path: string | null; // null until an untitled file is saved
  name: string;
  dirty: boolean;
  encoding: Encoding;
  crlf: boolean;
  /** Shown by a viewer instead of the code editor. */
  viewer?: ViewerKind;
};

/** Files that open in a viewer; a Markdown file can still be edited as text. */
export function viewerKind(path: string): ViewerKind | null {
  const extension = path.split(".").pop()?.toLowerCase() ?? "";
  if (extension === "pdf") return "pdf";
  if (extension === "md" || extension === "markdown") return "markdown";
  if (["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"].includes(extension)) return "image";
  return null;
}

type TextFile = { contents: string; encoding: Encoding; crlf: boolean };

// Kept outside Svelte's reactivity: EditorState is large and immutable.
type Session = {
  state: EditorState;
  saved: Text; // contents at the last save, to tell whether the document is dirty
  /** Where it was scrolled to when another tab took the editor. */
  scroll?: StateEffect<unknown>;
};

/** True if `path` is `dir` itself or anything inside it. */
export function isWithinPath(path: string, dir: string): boolean {
  if (samePath(path, dir)) return true;
  const prefix = path.slice(0, dir.length + 1);
  return samePath(prefix.slice(0, -1), dir) && /[\\/]/.test(prefix.slice(-1));
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** Compares paths regardless of separator style (and case, for Windows drive paths). */
export function samePath(a: string, b: string): boolean {
  const normalize = (p: string) => {
    const unified = p.replace(/\\/g, "/");
    return /^[a-z]:/i.test(unified) ? unified.toLowerCase() : unified;
  };
  return normalize(a) === normalize(b);
}

function fileFilters() {
  return [
    { name: i18n.t.dialogs.cFiles, extensions: ["c", "h", "cpp", "hpp", "cc"] },
    { name: i18n.t.dialogs.allFiles, extensions: ["*"] },
  ];
}

async function showError(text: string) {
  await message(text, { kind: "error", title: "cbit" });
}

class Workspace {
  documents = $state<OpenDocument[]>([]);
  activeId = $state<number | null>(null);
  hasUnsaved = $derived(this.documents.some((d) => d.dirty));
  active = $derived(this.documents.find((d) => d.id === this.activeId));
  /** Goes up on every edit, so other parts of the app can react to typing. */
  revision = $state(0);
  /** The last file saved, so a viewer of it can show the new version. */
  lastSave = $state.raw<{ path: string; at: number } | null>(null);

  private sessions = new Map<number, Session>();
  /** The path clangd knows each document by: its own, or a made-up one until it's saved. */
  private languagePaths = new Map<number, string>();
  /** Where "Save as" proposes a new file: set by the page to the open project's folder. */
  suggestSavePath: (name: string) => string | null = () => null;
  private view: EditorView | null = null;
  private nextId = 1;
  private untitledCount = 0;
  private diagnostics: Diagnostic[] = [];

  private listener = EditorView.updateListener.of((update) => {
    if (update.selectionSet || update.docChanged) this.syncCursor(update.state);
    if (!update.docChanged || this.activeId === null) return;
    this.revision++;

    const doc = this.find(this.activeId);
    const session = this.sessions.get(this.activeId);
    if (doc && session) doc.dirty = !update.state.doc.eq(session.saved);
  });

  /** Reformats the active file with clangd. Returns false when clangd can't (no clangd, not C). */
  format(): boolean {
    const view = this.editing;
    return view ? formatDocument(view) : false;
  }

  /** The editor, unless the active tab is a viewer (the editor then holds a hidden tab). */
  private get editing(): EditorView | null {
    return this.active && !this.active.viewer ? this.view : null;
  }

  attach(view: EditorView) {
    this.view = view;
  }

  detach() {
    this.view = null;
  }

  newFile(extension: "c" | "cpp" = "c") {
    this.untitledCount += 1;
    const name = `untitled-${this.untitledCount}.${extension}`;
    this.add(null, name, { contents: "", encoding: "utf-8", crlf: false });
  }

  /**
   * Opens a file, or switches to it if it's already open. Returns false if it couldn't be read.
   * `focus: false` leaves the keyboard focus where it is (e.g. on the project tree).
   */
  async openPath(path: string, { focus = true, asText = false } = {}): Promise<boolean> {
    const viewer = asText && !settings.examLocked ? null : viewerKind(path);
    if (viewer) {
      const open = this.documents.find((d) => d.viewer && d.path && samePath(d.path, path));
      if (open) {
        this.activate(open.id, { focus });
        return true;
      }
      const id = this.nextId++;
      this.documents.push({ id, path, name: fileName(path), dirty: false, encoding: "", crlf: false, viewer });
      this.activate(id, { focus });
      return true;
    }
    const alreadyOpen = this.findByPath(path);
    if (alreadyOpen) {
      this.activate(alreadyOpen.id, { focus });
      return true;
    }
    try {
      const file = await invoke<TextFile>("read_text_file", { path });
      this.add(path, fileName(path), file, { focus });
      return true;
    } catch (error) {
      await showError(`${format(i18n.t.dialogs.openError, { name: fileName(path) })}\n\n${examErrorText(error)}`);
      return false;
    }
  }

  /** Opens the file if needed and moves the cursor to line:column (1-based). */
  async goTo(path: string, line: number, column: number) {
    if (!(await this.openPath(path)) || !this.view || line < 1) return;

    const doc = this.view.state.doc;
    const target = doc.line(Math.min(line, doc.lines));
    const pos = Math.min(target.from + Math.max(column - 1, 0), target.to);
    this.view.dispatch({
      selection: { anchor: pos },
      effects: EditorView.scrollIntoView(pos, { y: "center" }),
    });
  }

  /** Shows the latest build's diagnostics in every open file. */
  showDiagnostics(diagnostics: Diagnostic[]) {
    this.diagnostics = diagnostics;
    for (const doc of this.documents) {
      this.applyToDocument(doc.id, { effects: setDiagnostics.of(this.diagnosticsFor(doc.path)) });
    }
  }

  /** clangd's errors for one file, as the user types. */
  showLiveDiagnostics(path: string, diagnostics: Diagnostic[]) {
    const doc = this.findByPath(path);
    if (doc) this.applyToDocument(doc.id, { effects: setDiagnostics.of(diagnostics) });
  }

  /** The breakpoints of every open file that has a path. */
  breakpoints(): { path: string; lines: number[] }[] {
    return this.documents.flatMap((doc) => {
      const state = this.currentState(doc.id);
      return doc.path && state ? [{ path: doc.path, lines: breakpointLines(state) }] : [];
    });
  }

  /** Includes unsaved files, which get a path when debugging builds them. */
  hasBreakpoints(): boolean {
    return this.documents.some((doc) => {
      const state = this.currentState(doc.id);
      return !!state && breakpointLines(state).length > 0;
    });
  }

  /** The path of the file whose editor state this is, if it's open. */
  pathOfState(state: EditorState): string | null {
    const doc = this.documents.find((d) => this.currentState(d.id) === state);
    return doc?.path ?? null;
  }

  toggleBreakpointAtCursor() {
    const view = this.editing;
    if (view) toggleBreakpointAt(view, view.state.selection.main.head);
  }

  /** The selected text, or the expression ("p->sig") at `coords` or the cursor: what Watch adds. */
  expressionToWatch(coords?: { x: number; y: number }): string | null {
    const view = this.editing;
    if (!view) return null;
    const { main } = view.state.selection;
    if (!main.empty) return view.state.sliceDoc(main.from, main.to).trim() || null;
    const pos = (coords && view.posAtCoords(coords)) ?? main.head;
    return expressionAt(view, pos)?.text ?? null;
  }

  /** The line under the cursor in the active file. */
  cursorLocation(): { path: string; line: number } | null {
    const doc = this.active;
    const view = this.editing;
    if (!doc?.path || !view) return null;
    return { path: doc.path, line: view.state.doc.lineAt(view.state.selection.main.head).number };
  }

  /**
   * Marks where the program is paused, opening the file if needed; null clears the mark.
   * Returns false if the file couldn't be opened.
   */
  async showDebugLine(location: { path: string; line: number } | null): Promise<boolean> {
    for (const doc of this.documents) this.applyToDocument(doc.id, { effects: setDebugLine.of(null) });
    if (!location) return true;
    if (!(await this.openPath(location.path, { focus: false }))) return false;
    const doc = this.findByPath(location.path);
    const state = doc && this.currentState(doc.id);
    if (!doc || !state || location.line > state.doc.lines) return false;
    const pos = state.doc.line(location.line).from;
    this.applyToDocument(doc.id, {
      effects: [setDebugLine.of(location.line), EditorView.scrollIntoView(pos, { y: "nearest", yMargin: 80 })],
    });
    return true;
  }

  /** The latest text of an open file (for clangd). */
  textOf(path: string): Text | null {
    const doc = this.findByPath(path);
    return doc ? (this.currentState(doc.id)?.doc ?? null) : null;
  }

  /** The editor, if this file is the one showing. */
  viewOf(path: string): EditorView | null {
    const doc = this.findByPath(path);
    return doc && doc.id === this.activeId ? this.view : null;
  }

  /** cbit itself rewrote this file (e.g. the project settings): show the new text, if it's open. */
  async reloadFromDisk(path: string) {
    const doc = this.findByPath(path);
    const state = doc && this.currentState(doc.id);
    if (!doc || !state) return;
    const file = await invoke<TextFile>("read_text_file", { path });
    this.applyToDocument(doc.id, { changes: { from: 0, to: state.doc.length, insert: file.contents } });
    this.sessions.get(doc.id)!.saved = this.currentState(doc.id)!.doc;
    doc.dirty = false;
  }

  isDirty(path: string): boolean {
    return this.findByPath(path)?.dirty ?? false;
  }

  /** clangd was restarted: connect every open file to the new one. */
  reattachLanguageServer() {
    for (const doc of this.documents) this.connectLanguageServer(doc);
  }

  /** clangd knows files by path: after a save or a move, the file rejoins under its new one. */
  private connectLanguageServer(doc: OpenDocument) {
    if (doc.viewer) return;
    const previous = this.languagePaths.get(doc.id);
    const path = this.languagePathFor(doc.path, doc.name);
    if (previous && (!path || !samePath(previous, path))) languageServer.release(previous);
    if (path) this.languagePaths.set(doc.id, path);
    else this.languagePaths.delete(doc.id);
    const extension = path ? languageServer.extensionFor(path, doc.name) : [];
    this.applyToDocument(doc.id, { effects: languageServerSlot.reconfigure(extension) });
  }

  private languagePathFor(path: string | null, name: string): string | null {
    return path ?? languageServer.untitledPath(name);
  }

  /** Applies a change from outside the editor (e.g. clangd) to an open file. */
  applyToFile(path: string, update: TransactionSpec) {
    const doc = this.findByPath(path);
    if (doc) this.applyToDocument(doc.id, update);
  }

  private applyToDocument(id: number, update: TransactionSpec) {
    if (id === this.activeId && this.view && this.sessions.has(id)) {
      this.view.dispatch(update);
    } else {
      const session = this.sessions.get(id);
      if (session) session.state = session.state.update(update).state;
    }
  }

  /** Returns false if the document wasn't saved (cancelled or failed). */
  async save(id = this.activeId): Promise<boolean> {
    const doc = id === null ? undefined : this.find(id);
    if (!doc) return false;
    if (doc.viewer) return true;
    if (doc.path === null) return this.saveAs(doc.id);
    return this.write(doc, doc.path);
  }

  async saveAs(id = this.activeId): Promise<boolean> {
    const doc = id === null ? undefined : this.find(id);
    if (!doc || doc.viewer) return false;

    const defaultPath = doc.path ?? this.suggestSavePath(doc.name) ?? doc.name;
    const path = await pickSavePath(defaultPath, fileFilters());
    if (!path) return false;
    return this.write(doc, path);
  }

  /** Saves every dirty document, or only those whose path matches `filter`. */
  async saveAll(filter?: (path: string) => boolean): Promise<boolean> {
    const docs = this.documents.filter((d) => d.dirty && (!filter || (d.path && filter(d.path))));
    for (const doc of docs) {
      if (!(await this.save(doc.id))) return false;
    }
    return true;
  }

  /** After a file or folder moved on disk, points the affected tabs at the new paths. */
  renamePaths(oldPath: string, newPath: string) {
    for (const doc of this.documents) {
      if (!doc.path || !isWithinPath(doc.path, oldPath)) continue;
      doc.path = newPath + doc.path.slice(oldPath.length);
      doc.name = fileName(doc.path);
      this.connectLanguageServer(doc);
    }
  }

  /** Closes, without asking, the tabs of a file or folder that no longer exists. */
  forget(path: string) {
    const gone = this.documents.filter((d) => d.path && isWithinPath(d.path, path));
    for (const doc of gone) {
      this.remove(doc);
    }
    if (this.activeId !== null && !this.find(this.activeId)) {
      this.activeId = null;
      if (this.documents.length > 0) this.activate(this.documents[0].id);
    }
  }

  /** Closes every tab after asking about unsaved changes. Returns false if cancelled. */
  async closeAll(): Promise<boolean> {
    if (!(await this.confirmQuit())) return false;
    for (const doc of [...this.documents]) this.remove(doc);
    this.activeId = null;
    return true;
  }

  async close(id = this.activeId) {
    const doc = id === null ? undefined : this.find(id);
    if (!doc) return;

    if (doc.dirty) {
      this.activate(doc.id);
      const t = i18n.t.dialogs;
      const answer = await message(format(t.saveChanges, { name: doc.name }), {
        title: "cbit",
        kind: "warning",
        buttons: { yes: t.save, no: t.dontSave, cancel: t.cancel },
      });
      if (answer === t.save) {
        if (!(await this.save(doc.id))) return;
      } else if (answer !== t.dontSave) {
        return;
      }
    }

    const index = this.documents.findIndex((d) => d.id === doc.id);
    this.remove(doc);

    if (this.activeId === doc.id) {
      this.activeId = null;
      const neighbor = this.documents[Math.min(index, this.documents.length - 1)];
      if (neighbor) this.activate(neighbor.id);
    }
  }

  /** Asks what to do with unsaved changes. Returns true if it's OK to quit. */
  async confirmQuit(): Promise<boolean> {
    if (!this.hasUnsaved) return true;

    const t = i18n.t.dialogs;
    const answer = await message(t.unsavedOnQuit, {
      title: "cbit",
      kind: "warning",
      buttons: { yes: t.saveAll, no: t.quitWithoutSaving, cancel: t.cancel },
    });
    if (answer === t.saveAll) return this.saveAll();
    return answer === t.quitWithoutSaving;
  }

  activate(id: number, { focus = true } = {}) {
    if (this.find(id)?.viewer) {
      this.storeActiveState();
      this.activeId = id;
      return;
    }
    const session = this.sessions.get(id);
    if (!session || !this.view) return;

    this.storeActiveState();
    this.activeId = id;
    this.view.setState(session.state);
    // The editor keeps the previous tab's scroll otherwise: a new one starts at its cursor.
    this.view.dispatch({
      effects: session.scroll ?? EditorView.scrollIntoView(session.state.selection.main.head, { y: "start" }),
    });
    this.syncCursor(session.state);
    // Wait for Svelte to show the editor: a hidden element can't take focus.
    if (focus) tick().then(() => this.view?.focus());
  }

  /** Moves a tab to another position. */
  move(id: number, toIndex: number) {
    const from = this.documents.findIndex((d) => d.id === id);
    const to = Math.max(0, Math.min(toIndex, this.documents.length - 1));
    if (from === -1 || from === to) return;
    const [doc] = this.documents.splice(from, 1);
    this.documents.splice(to, 0, doc);
  }

  /** Moves the active tab one position left (-1) or right (+1). */
  moveActive(offset: number) {
    if (this.activeId === null) return;
    const index = this.documents.findIndex((d) => d.id === this.activeId);
    this.move(this.activeId, index + offset);
  }

  undo() {
    if (this.editing) undo(this.editing);
  }

  redo() {
    if (this.editing) redo(this.editing);
  }

  private add(
    path: string | null,
    name: string,
    { contents, encoding, crlf }: TextFile,
    { focus = true } = {},
  ) {
    const languagePath = this.languagePathFor(path, name);
    const state = EditorState.create({
      doc: contents,
      extensions: createExtensions(name, this.listener, languageServer.extensionFor(languagePath, name)),
    }).update({ effects: setDiagnostics.of(this.diagnosticsFor(path)) }).state;
    const id = this.nextId++;
    if (languagePath) this.languagePaths.set(id, languagePath);
    this.sessions.set(id, { state, saved: state.doc });
    this.documents.push({ id, path, name, dirty: false, encoding, crlf });
    this.activate(id, { focus });
  }

  private async write(doc: OpenDocument, path: string): Promise<boolean> {
    const state = this.currentState(doc.id);
    if (!state) return false;

    try {
      doc.encoding = await invoke<Encoding>("write_text_file", {
        path,
        contents: state.doc.toString(),
        encoding: doc.encoding,
        crlf: doc.crlf,
      });
    } catch (error) {
      await showError(`${format(i18n.t.dialogs.saveError, { name: fileName(path) })}\n\n${examErrorText(error)}`);
      return false;
    }

    this.sessions.get(doc.id)!.saved = state.doc;
    const previous = doc.path;
    doc.path = path;
    doc.name = fileName(path);
    doc.dirty = false;
    this.lastSave = { path, at: Date.now() };
    if (previous === null || !samePath(previous, path)) this.connectLanguageServer(doc);
    if (/\.cbit$/i.test(path)) languageServer.projectFileSaved(path);
    return true;
  }

  /** The view holds the live state of the active document; sessions hold the rest. */
  private currentState(id: number): EditorState | undefined {
    if (id === this.activeId && this.view && this.sessions.has(id)) return this.view.state;
    return this.sessions.get(id)?.state;
  }

  private storeActiveState() {
    if (this.activeId === null || !this.view) return;
    const session = this.sessions.get(this.activeId);
    if (!session) return;
    session.state = this.view.state;
    session.scroll = this.view.scrollSnapshot();
  }

  private syncCursor(state: EditorState) {
    const head = state.selection.main.head;
    const line = state.doc.lineAt(head);
    cursor.line = line.number;
    cursor.column = head - line.from + 1;
  }

  /** Drops a tab's document (and tells clangd the file is closed). */
  private remove(doc: OpenDocument) {
    const index = this.documents.findIndex((d) => d.id === doc.id);
    if (index !== -1) this.documents.splice(index, 1);
    this.sessions.delete(doc.id);
    const languagePath = this.languagePaths.get(doc.id);
    if (languagePath) languageServer.release(languagePath);
    this.languagePaths.delete(doc.id);
  }

  private diagnosticsFor(path: string | null): Diagnostic[] {
    return path ? this.diagnostics.filter((d) => samePath(d.file, path)) : [];
  }

  /** Also finds an unsaved document by the made-up path clangd knows it by. */
  private findByPath(path: string): OpenDocument | undefined {
    return this.documents.find((d) => {
      if (d.viewer) return false;
      const own = d.path ?? this.languagePaths.get(d.id);
      return own !== undefined && samePath(own, path);
    });
  }

  private find(id: number): OpenDocument | undefined {
    return this.documents.find((d) => d.id === id);
  }
}

export const workspace = new Workspace();
