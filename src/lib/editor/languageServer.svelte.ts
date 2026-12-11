import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  LSPClient,
  LSPPlugin,
  Workspace,
  jumpToDefinitionKeymap,
  serverCompletion,
  signatureHelp,
  type WorkspaceFile,
} from "@codemirror/lsp-client";
import { ChangeSet, type Extension, type Text, type TransactionSpec } from "@codemirror/state";
import { EditorView, ViewPlugin, keymap } from "@codemirror/view";
import type { Diagnostic, Severity } from "./diagnostics";
import { hoverDocumentation } from "./hover";
import { settings } from "$lib/settings/settings.svelte";

const C_LIKE = /\.(c|h|cc|cpp|cxx|c\+\+|hh|hpp|hxx)$/i;

type Mode = "c" | "cpp";

/** C or C++ by extension; a .h fits either, so it doesn't decide. */
function modeOf(name: string): Mode | null {
  if (/\.c$/i.test(name)) return "c";
  if (/\.(cc|cpp|cxx|c\+\+|hh|hpp|hxx)$/i.test(name)) return "cpp";
  return null;
}

/** How long after the last keystroke edits are sent to clangd (which then re-checks the file). */
const SYNC_DELAY_MS = 300;

/**
 * Sends edits to clangd shortly after typing stops, so its errors update on their own. The
 * library only does this inside its own diagnostics extension, which cbit replaces with the
 * Error Lens style; without it, edits went out only with the next completion or hover request.
 */
const autoSync = ViewPlugin.fromClass(
  class {
    private timer: ReturnType<typeof setTimeout> | undefined;

    constructor(private view: EditorView) {}

    update(update: { docChanged: boolean }) {
      if (!update.docChanged) return;
      clearTimeout(this.timer);
      this.timer = setTimeout(() => LSPPlugin.get(this.view)?.client.sync(), SYNC_DELAY_MS);
    }

    destroy() {
      clearTimeout(this.timer);
    }
  },
);

export function pathToUri(path: string): string {
  const unified = path.replace(/\\/g, "/");
  const absolute = unified.startsWith("/") ? unified : `/${unified}`; // C:/x -> /C:/x
  return "file://" + absolute.split("/").map(encodeURIComponent).join("/");
}

export function uriToPath(uri: string): string {
  const path = decodeURIComponent(uri.replace(/^file:\/\//, ""));
  return /^\/[A-Za-z]:/.test(path) ? path.slice(1) : path; // /C:/x -> C:/x
}

/** What the language server needs from the rest of the app. */
export type LspHost = {
  /** The latest text of an open document. */
  getDoc(uri: string): Text | null;
  /** The editor, if that document is the one showing. */
  getView(uri: string): EditorView | null;
  /** Applies an edit from the server (e.g. a rename) to an open document. */
  applyUpdate(uri: string, update: TransactionSpec): void;
  /** Opens a document in a tab, e.g. to jump to a definition in another file. */
  display(uri: string): Promise<EditorView | null>;
  showDiagnostics(path: string, diagnostics: Diagnostic[]): void;
  /** clangd was restarted: the open files have to be connected to the new one. */
  reattach(): void;
  /** The project folder a file belongs to (its own folder for single files). */
  rootFor(path: string): string;
  /** Whether the folder is the open project's, whose compile commands tell clangd each file's language. */
  isProject(root: string): boolean;
  /** Where an unsaved file pretends to be: the open project's folder, else a temporary one. */
  untitledFolder(): string | null;
  /** Writes compile_commands.json for that root, if it's a project; returns its folder. */
  compileCommandsFor(root: string): Promise<string | null>;
};

type TrackedFile = WorkspaceFile & { doc: Text };

/**
 * cbit shows every tab in one editor and swaps its state, so the default workspace (one editor
 * per file) would close and reopen files in clangd on every tab switch. This one keeps a file
 * open in clangd for as long as its tab is open.
 */
class TabsWorkspace extends Workspace {
  files: TrackedFile[] = [];

  constructor(
    client: LSPClient,
    private host: LspHost,
  ) {
    super(client);
  }

  syncFiles() {
    const updates = [];
    for (const file of this.files) {
      const view = this.host.getView(file.uri);
      const plugin = view && LSPPlugin.get(view);
      const latest = view ? view.state.doc : this.host.getDoc(file.uri);
      if (!latest || latest.eq(file.doc)) {
        plugin?.clear();
        continue;
      }
      // The showing editor tracks exact changes; otherwise send the whole new text.
      const changes =
        plugin && !plugin.unsyncedChanges.empty && plugin.syncedDoc.eq(file.doc)
          ? plugin.unsyncedChanges
          : ChangeSet.of([{ from: 0, to: file.doc.length, insert: latest }], file.doc.length);
      updates.push({ file, prevDoc: file.doc, changes });
      file.doc = latest;
      file.version++;
      plugin?.clear();
    }
    return updates;
  }

  openFile(uri: string, languageId: string, view: EditorView) {
    if (this.getFile(uri)) return; // switching back to a tab
    const host = this.host;
    const file: TrackedFile = { uri, languageId, version: 0, doc: view.state.doc, getView: () => host.getView(uri) };
    this.files.push(file);
    this.client.didOpen(file);
  }

  /** Called when the tab stops showing; the file stays open until its tab closes. */
  closeFile() {
    queueMicrotask(() => this.client.sync());
  }

  /** The tab was closed. */
  release(uri: string) {
    if (!this.getFile(uri)) return;
    this.files = this.files.filter((file) => file.uri !== uri);
    this.client.didClose(uri);
  }

  updateFile(uri: string, update: TransactionSpec) {
    this.host.applyUpdate(uri, update);
  }

  displayFile(uri: string) {
    return this.host.display(uri);
  }
}

const REQUEST_TIMEOUT_MS = 20_000;

/** clangd is restarted when it exits on its own, but not more than this in a few minutes. */
const MAX_RESTARTS = 3;
const RESTART_WINDOW_MS = 5 * 60_000;

const SEVERITIES: Record<number, Severity> = { 1: "error", 2: "warning" };

type LspDiagnostic = {
  range: { start: { line: number; character: number } };
  severity?: number;
  code?: string | number;
  message: string;
};

/** clangd's include-cleaner hints: noise for students still writing their first #includes. */
const HIDDEN_CODES = new Set(["unused-includes", "missing-includes"]);

/** clangd: completion, hover documentation, signature help and errors as you type. */
class LanguageServer {
  /**
   * "unavailable" when clangd isn't installed: everything else keeps working without it.
   * "stopped" when it kept exiting on its own and cbit gave up restarting it.
   */
  status = $state<"unknown" | "unavailable" | "off" | "starting" | "ready" | "stopped">("unknown");
  private client: LSPClient | null = null;
  private root: string | null = null;
  private host: LspHost | null = null;
  private unlisten: UnlistenFn[] = [];
  /** Where the bundled compiler's headers are (Windows installer); empty elsewhere. */
  private fallbackFlags: Record<Mode, string[]> = { c: [], cpp: [] };
  /** What files without compile commands (single files, headers) are taken as. */
  private mode: Mode = "c";
  /** When clangd was restarted after exiting on its own, to give up if it keeps crashing. */
  private restarts: number[] = [];

  setHost(host: LspHost) {
    this.host = host;
  }

  /** Checks once, at startup, whether clangd is installed. */
  async detect() {
    if (!isTauri()) {
      this.status = "unavailable";
      return;
    }
    const [available, c, cpp] = await Promise.all([
      invoke<boolean>("clangd_available"),
      invoke<string[]>("clangd_fallback_flags", { cpp: false }),
      invoke<string[]>("clangd_fallback_flags", { cpp: true }),
    ]);
    this.fallbackFlags = { c, cpp };
    this.status = available ? "off" : "unavailable";
  }

  /** Single files are built with the standard chosen in Preferences; clangd should agree. */
  private cStandard(): string[] {
    return settings.values.cStandard ? [`-std=${settings.values.cStandard}`] : [];
  }

  /** The compiler, the C standard or the format style changed: clangd learns them by starting over. */
  async restart() {
    const running = this.client !== null;
    this.stop();
    await this.detect();
    if (running) this.host?.reattach();
  }

  /** Editor extension for a document; empty when clangd can't help with it. */
  extensionFor(path: string | null, name: string): Extension {
    if (!path || !C_LIKE.test(name) || this.status === "unavailable" || this.status === "unknown") return [];
    const client = this.clientFor(path, name);
    return client ? client.plugin(pathToUri(path), modeOf(name) === "cpp" ? "cpp" : "c") : [];
  }

  /** The project's .cbit was saved: its include folders or flags may have changed. */
  async projectFileSaved(file: string) {
    const client = this.client;
    if (!client || this.status !== "ready" || this.host?.rootFor(file) !== this.root) return;
    try {
      const changes = await invoke("compilation_database_changes", { file });
      client.notification("workspace/didChangeConfiguration", { settings: { compilationDatabaseChanges: changes } });
    } catch (error) {
      console.warn("Couldn't update clangd's compile commands:", error);
    }
  }

  /**
   * clangd needs a path for every file, but works on the text cbit sends, so an unsaved file gets
   * a made-up one, never written to disk. It goes where clangd is already running (or the
   * project's folder) so the file gets the project's flags and headers without starting another.
   */
  untitledPath(name: string): string | null {
    const folder = this.root ?? this.host?.untitledFolder();
    return folder ? `${folder.replace(/[\\/]$/, "")}/.cbit-${name}` : null;
  }

  /** The tab with this file was closed. */
  release(path: string) {
    (this.client?.workspace as TabsWorkspace | undefined)?.release(pathToUri(path));
  }

  stop() {
    this.client?.disconnect();
    this.client = null;
    this.root = null;
    this.unlisten.forEach((stop) => stop());
    this.unlisten = [];
    if (this.status === "ready" || this.status === "starting") this.status = "off";
    if (isTauri()) invoke("lsp_stop");
  }

  /** One clangd per project (or per folder, for single files); started on first use. */
  private clientFor(path: string, name: string): LSPClient | null {
    const host = this.host;
    if (!host) return null;
    const root = host.rootFor(path);
    // Single files have no compile commands, and C mode (-xc) would read a .cpp as C. C++ mode
    // still reads .c files as C, so it only ever switches from C to C++, never back.
    const toCpp = modeOf(name) === "cpp" && this.mode === "c" && !host.isProject(root);
    if (this.client && this.root === root && !toCpp) return this.client;
    const switching = this.client !== null && this.root === root;
    this.mode = this.root === root && this.mode === "cpp" ? "cpp" : (modeOf(name) ?? "c");
    // The files already open were tied to the clangd being replaced.
    if (switching) queueMicrotask(() => host.reattach());

    this.stop();
    const client = new LSPClient({
      workspace: (c) => new TabsWorkspace(c, host),
      // The default 3 s isn't enough for clangd's first start on a slow lab PC (or with an
      // antivirus scanning it); timing out left the editor without clangd until a restart.
      timeout: REQUEST_TIMEOUT_MS,
      // Files clangd has no compile command for (headers, new files, single files) default to
      // C++; in a C project that drags C++'s standard library into completion.
      initializationOptions: {
        fallbackFlags: this.mode === "c" ? ["-xc", ...this.cStandard(), ...this.fallbackFlags.c] : this.fallbackFlags.cpp,
      },
      extensions: [
        serverCompletion({ override: true }),
        hoverDocumentation,
        signatureHelp(),
        keymap.of(jumpToDefinitionKeymap),
        autoSync,
      ],
      notificationHandlers: {
        "textDocument/publishDiagnostics": (_client, params: { uri: string; diagnostics: LspDiagnostic[] }) => {
          host.showDiagnostics(
            uriToPath(params.uri),
            params.diagnostics
              .filter((d) => !HIDDEN_CODES.has(String(d.code)))
              .map((d) => ({
                file: uriToPath(params.uri),
                line: d.range.start.line + 1,
                column: d.range.start.character + 1,
                severity: SEVERITIES[d.severity ?? 1] ?? "note",
                // cbit doesn't offer clangd's quick fixes (yet), so don't promise them.
                // clangd appends notes (each overload it tried, with paths into the standard
                // library); inline, they buried the actual error.
                message: d.message.split("\n")[0].replace(/ \(fix available\)$/, ""),
                outputLine: -1,
              })),
          );
          return true;
        },
      },
    });
    this.client = client;
    this.root = root;
    this.start(client, root);
    return client;
  }

  private async start(client: LSPClient, root: string) {
    this.status = "starting";
    try {
      const compileCommands = await this.host!.compileCommandsFor(root);
      if (this.client !== client) return; // replaced while starting

      const handlers = new Set<(message: string) => void>();
      this.unlisten.push(
        await listen<string>("lsp://message", (event) => handlers.forEach((handle) => handle(event.payload))),
        await listen("lsp://exit", () => {
          if (this.client !== client) return;
          this.stop();
          this.restarts = this.restarts.filter((time) => Date.now() - time < RESTART_WINDOW_MS);
          if (this.restarts.length >= MAX_RESTARTS) {
            this.status = "stopped";
            return;
          }
          this.restarts.push(Date.now());
          this.host?.reattach();
        }),
      );
      await invoke("lsp_start", { root, compileCommandsDir: compileCommands, formatStyle: settings.values.formatStyle });
      if (this.client !== client) return;

      client.connect({
        send: (message) => {
          invoke("lsp_send", { message }).catch(() => {});
        },
        subscribe: (handler) => handlers.add(handler),
        unsubscribe: (handler) => handlers.delete(handler),
      });
      await client.initializing;
      if (this.client === client) this.status = "ready";
    } catch (error) {
      if (this.client !== client) return;
      this.status = error === "clangd-not-found" ? "unavailable" : "off";
      console.warn("clangd didn't start:", error);
    }
  }
}

export const languageServer = new LanguageServer();
