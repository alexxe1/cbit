import { tick } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import { message, open, save } from "@tauri-apps/plugin-dialog";
import { redo, undo } from "@codemirror/commands";
import { EditorState, type Text } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { cursor } from "./cursor.svelte";
import { createExtensions } from "./extensions";
import { setDiagnostics, type Diagnostic } from "./diagnostics";

export type OpenDocument = {
  id: number;
  path: string | null; // null until an untitled file is saved
  name: string;
  dirty: boolean;
};

// Kept outside Svelte's reactivity: EditorState is large and immutable.
type Session = {
  state: EditorState;
  saved: Text; // contents at the last save, to tell whether the document is dirty
};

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

  private sessions = new Map<number, Session>();
  private view: EditorView | null = null;
  private nextId = 1;
  private untitledCount = 0;
  private diagnostics: Diagnostic[] = [];

  private listener = EditorView.updateListener.of((update) => {
    if (update.selectionSet || update.docChanged) this.syncCursor(update.state);
    if (!update.docChanged || this.activeId === null) return;

    const doc = this.find(this.activeId);
    const session = this.sessions.get(this.activeId);
    if (doc && session) doc.dirty = !update.state.doc.eq(session.saved);
  });

  attach(view: EditorView) {
    this.view = view;
  }

  detach() {
    this.view = null;
  }

  newFile() {
    this.untitledCount += 1;
    this.add(null, `untitled-${this.untitledCount}.c`, "");
  }

  async openFile() {
    const selected = await open({ multiple: true, filters: fileFilters() });
    if (!selected) return;

    for (const path of selected) {
      await this.openPath(path);
    }
  }

  /** Opens a file, or switches to it if it's already open. Returns false if it couldn't be read. */
  async openPath(path: string): Promise<boolean> {
    const alreadyOpen = this.findByPath(path);
    if (alreadyOpen) {
      this.activate(alreadyOpen.id);
      return true;
    }
    try {
      const contents = await invoke<string>("read_text_file", { path });
      this.add(path, fileName(path), contents);
      return true;
    } catch (error) {
      await showError(`${format(i18n.t.dialogs.openError, { name: fileName(path) })}\n\n${error}`);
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
    this.storeActiveState();
    for (const doc of this.documents) {
      const effects = setDiagnostics.of(this.diagnosticsFor(doc.path));
      if (doc.id === this.activeId && this.view) {
        this.view.dispatch({ effects });
      } else {
        const session = this.sessions.get(doc.id);
        if (session) session.state = session.state.update({ effects }).state;
      }
    }
  }

  /** Returns false if the document wasn't saved (cancelled or failed). */
  async save(id = this.activeId): Promise<boolean> {
    const doc = id === null ? undefined : this.find(id);
    if (!doc) return false;
    if (doc.path === null) return this.saveAs(doc.id);
    return this.write(doc, doc.path);
  }

  async saveAs(id = this.activeId): Promise<boolean> {
    const doc = id === null ? undefined : this.find(id);
    if (!doc) return false;

    const path = await save({ defaultPath: doc.path ?? doc.name, filters: fileFilters() });
    if (!path) return false;
    return this.write(doc, path);
  }

  async saveAll(): Promise<boolean> {
    for (const doc of this.documents.filter((d) => d.dirty)) {
      if (!(await this.save(doc.id))) return false;
    }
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
    this.documents.splice(index, 1);
    this.sessions.delete(doc.id);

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

  activate(id: number) {
    const session = this.sessions.get(id);
    if (!session || !this.view) return;

    this.storeActiveState();
    this.activeId = id;
    this.view.setState(session.state);
    this.syncCursor(session.state);
    // Wait for Svelte to show the editor: a hidden element can't take focus.
    tick().then(() => this.view?.focus());
  }

  undo() {
    if (this.view) undo(this.view);
  }

  redo() {
    if (this.view) redo(this.view);
  }

  private add(path: string | null, name: string, contents: string) {
    const state = EditorState.create({
      doc: contents,
      extensions: createExtensions(name, this.listener),
    }).update({ effects: setDiagnostics.of(this.diagnosticsFor(path)) }).state;
    const id = this.nextId++;
    this.sessions.set(id, { state, saved: state.doc });
    this.documents.push({ id, path, name, dirty: false });
    this.activate(id);
  }

  private async write(doc: OpenDocument, path: string): Promise<boolean> {
    const state = this.currentState(doc.id);
    if (!state) return false;

    try {
      await invoke("write_text_file", { path, contents: state.doc.toString() });
    } catch (error) {
      await showError(`${format(i18n.t.dialogs.saveError, { name: fileName(path) })}\n\n${error}`);
      return false;
    }

    this.sessions.get(doc.id)!.saved = state.doc;
    doc.path = path;
    doc.name = fileName(path);
    doc.dirty = false;
    return true;
  }

  /** The view holds the live state of the active document; sessions hold the rest. */
  private currentState(id: number): EditorState | undefined {
    if (id === this.activeId && this.view) return this.view.state;
    return this.sessions.get(id)?.state;
  }

  private storeActiveState() {
    if (this.activeId === null || !this.view) return;
    const session = this.sessions.get(this.activeId);
    if (session) session.state = this.view.state;
  }

  private syncCursor(state: EditorState) {
    const head = state.selection.main.head;
    const line = state.doc.lineAt(head);
    cursor.line = line.number;
    cursor.column = head - line.from + 1;
  }

  private diagnosticsFor(path: string | null): Diagnostic[] {
    return path ? this.diagnostics.filter((d) => samePath(d.file, path)) : [];
  }

  private findByPath(path: string): OpenDocument | undefined {
    return this.documents.find((d) => d.path !== null && samePath(d.path, path));
  }

  private find(id: number): OpenDocument | undefined {
    return this.documents.find((d) => d.id === id);
  }
}

export const workspace = new Workspace();
