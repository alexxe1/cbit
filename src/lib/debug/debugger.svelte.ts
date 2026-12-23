import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { message } from "@tauri-apps/plugin-dialog";
import { build } from "$lib/build/build.svelte";
import { onBreakpointToggle } from "$lib/editor/breakpoints";
import { setDebugValueProvider } from "$lib/editor/debugHover";
import { isWithinPath, workspace } from "$lib/editor/workspace.svelte";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { bottomPanel } from "$lib/panel.svelte";
import { project } from "$lib/project/project.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { terminal } from "$lib/terminal.svelte";

// gdb's replies, as debugger.rs turns them into JSON. Values are strings, lists or objects.
type Results = Record<string, any>;
type MiRecord = {
  token: number | null;
  kind: "result" | "exec" | "status" | "notify" | "console" | "target" | "log";
  class: string;
  results: Results;
  text: string | null;
};

export type DebugStatus = "idle" | "starting" | "running" | "paused";

export type Frame = {
  level: number;
  func: string;
  /** Full path of the source file; null for code without debugging information (libc). */
  path: string | null;
  file: string | null;
  line: number | null;
};

export type Variable = {
  /** gdb's name for the variable object that tracks it. */
  handle: string;
  name: string;
  value: string;
  type: string;
  /** It has members or elements to show. */
  expandable: boolean;
  /** Its value differs from the last pause. */
  changed: boolean;
  /** A watch gdb couldn't evaluate here, and why. */
  error?: string;
  /** The same across pauses ("main/notas/[2]"): what tells a change, and what stays expanded. */
  key: string;
};

type Location = { path: string; line: number };

/** Big arrays only show their first elements. */
const MAX_CHILDREN = 100;

/** A GDB/MI string argument. */
function quote(text: string): string {
  return `"${text.replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"`;
}

function parentDir(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"))) || path;
}

function toFrame(frame: Results): Frame {
  return {
    level: Number(frame.level ?? 0),
    func: frame.func ?? "??",
    path: frame.fullname ?? null,
    file: frame.file ?? null,
    line: frame.line ? Number(frame.line) : null,
  };
}

/** Array elements are named by index; they read better as [0], [1]... */
function childLabel(expression: string): string {
  return /^\d+$/.test(expression) ? `[${expression}]` : expression;
}

class Debugger {
  status = $state<DebugStatus>("idle");
  frames = $state.raw<Frame[]>([]);
  selectedFrame = $state(0);
  variables = $state.raw<Variable[]>([]);
  /** The watch expressions, in the order added, with their values at this pause. */
  watches = $state.raw<Variable[]>([]);
  /** Loaded members and elements, by the parent's handle. */
  children = $state.raw<Record<string, Variable[]>>({});
  /** By key, so an expanded array stays expanded at the next step. */
  expanded = $state<Record<string, boolean>>({});
  /** Why the program stopped, when it was a crash ("Segmentation fault"). */
  signal = $state<string | null>(null);

  active = $derived(this.status !== "idle");

  /** Events carry the session's id, so late ones from an earlier session are ignored. */
  private sessionId = 0;
  private listening: Promise<unknown> | null = null;
  /** gdb's breakpoint numbers, by "path\nline". */
  private inserted = new Map<string, string>();
  /** Values at the last pause, by key. */
  private previous = new Map<string, string>();
  /** Between gdb attaching to the paused program (Windows) and the program running. */
  private attaching = false;
  /**
   * gdb attached to the program instead of starting it (Windows). gdb then runs synchronously:
   * in async mode the attached program could stay frozen. So gdb reads no commands while the
   * program runs, and breakpoints set meanwhile wait for the next pause.
   */
  private attached = false;
  /** Resolves when the stop that attaching adds has come and gone. */
  private drained: (() => void) | null = null;
  /** That stop came, even after `drained` gave up waiting (slow computers): it needs a continue. */
  private trapped = false;
  /** Stop has ended the program; what gdb reports about it no longer matters. */
  private ending = false;
  /** The project's folder or the single file being debugged: deleting it ends the session. */
  private target: string | null = null;
  private watchTimer: ReturnType<typeof setInterval> | undefined;

  constructor() {
    onBreakpointToggle(() => {
      if (this.active && !(this.attached && this.status === "running")) this.syncBreakpoints();
    });
    setDebugValueProvider((expression) => this.evaluate(expression));
    // On Windows a program that's running can't be rebuilt, and a rebuilt one wouldn't match.
    build.beforeBuild = () => this.stop();
    project.onUnload = async () => {
      await this.stop();
      build.forget();
      await terminal.forget();
    };
    project.onRemoved = async (path) => {
      const paused = this.frames[this.selectedFrame]?.path ?? null;
      if ([this.target, paused].some((file) => file && isWithinPath(file, path))) await this.stop();
    };
  }

  private listen() {
    this.listening ??= Promise.all([
      listen<{ id: number; record: MiRecord }>("debug://record", (event) => {
        if (event.payload.id === this.sessionId) this.onRecord(event.payload.record);
      }),
      listen<{ id: number }>("debug://exit", (event) => {
        if (event.payload.id === this.sessionId && this.active) this.finish();
      }),
      // The user closed the program's terminal window.
      listen("debug://terminal-closed", () => this.stop()),
    ]);
    return this.listening;
  }

  private async send(command: string): Promise<MiRecord> {
    const reply = await invoke<MiRecord>("debug_send", { command });
    if (reply.class === "error") throw new Error(reply.results.msg ?? command);
    return reply;
  }

  /** Only does something with CBIT_GDB_TRACE set (see debugger.rs). */
  private trace(text: string) {
    invoke("debug_trace", { text }).catch(() => {});
  }

  /** For commands whose failure only means there's nothing to show. */
  private async trySend(command: string): Promise<MiRecord | null> {
    try {
      return await this.send(command);
    } catch {
      return null;
    }
  }

  /** F8: starts debugging, or continues when paused. `until` stops there first (Run to cursor). */
  async start(until?: Location) {
    if (this.status === "paused") return this.continue();
    if (this.status !== "idle" || !isTauri()) return;
    const t = i18n.t.debug;
    if (!(await invoke<boolean>("debugger_available"))) {
      const text = /Mac/.test(navigator.userAgent) ? t.unsupported : t.notFound;
      await message(text, { title: "cbit", kind: "warning" });
      return;
    }
    const atMain = until ? false : await this.askWithoutBreakpoints();
    if (atMain === null) return;
    if (!(await this.ensureDebugInfo())) return;
    const result = await build.buildActive();
    if (!result) return;

    this.status = "starting";
    this.target = project.current?.root ?? workspace.active?.path ?? null;
    const id = ++this.sessionId;
    await this.listen();
    try {
      const external = settings.runIn === "external";
      const { device, pid } = await terminal.openForDebugger(external, result.executable);
      if ((device || pid !== null) && !external) bottomPanel.show("terminal");
      await invoke("debug_start", { id, dir: parentDir(result.executable) });
      // mi-async lets breakpoints change while the program runs.
      const async = pid === null ? "mi-async on" : "mi-async off";
      // unwindonsignal: a watch that calls a function which crashes leaves the program where it was.
      // style: otherwise error messages bring terminal color codes along.
      const gdbSettings = ["confirm off", async, "print pretty off", "debuginfod enabled off", "unwindonsignal on", "style enabled off"];
      for (const setting of gdbSettings) {
        await this.trySend(`-gdb-set ${setting}`);
      }
      if (!device && pid === null) await this.trySend("-gdb-set new-console on");
      await this.send(`-file-exec-and-symbols ${quote(result.executable)}`);
      if (device) await this.send(`-inferior-tty-set ${quote(device)}`);
      if (pid !== null) {
        // Attaching stops the program; that stop isn't one to show.
        this.attaching = this.attached = true;
        await this.send(`-target-attach ${pid}`);
      }
      await this.syncBreakpoints();
      if (until) await this.trySend(`-break-insert -t -f --source ${quote(until.path)} --line ${until.line}`);
      if (atMain) await this.trySend("-break-insert -t main");
      if (pid !== null) {
        // Attaching adds a thread that stops the program once more (DbgBreakPoint). It runs and
        // ends while the program is still paused, so it can't cut a step short later.
        this.trapped = false; // the stop from attaching itself isn't the one
        const drained = new Promise<boolean>((resolve) => {
          this.drained = () => resolve(true);
          // It never came on a real Windows 10 (gdb takes it itself); if it does, late, it's
          // still continued (`trapped`, or the attached SIGTRAP case in stopped()).
          setTimeout(() => resolve(false), 300);
        });
        await this.send("-exec-continue");
        const came = await drained;
        this.drained = null;
        this.trace(`attach stop ${came ? "came" : "not yet"}, trapped ${this.trapped}`);
        await terminal.resumeDebugged();
        this.attaching = false;
        this.trace(`resumed, trapped ${this.trapped}`);
        if (this.trapped) await this.send("-exec-continue");
        this.trapped = false;
      } else {
        await this.send("-exec-run");
      }
      this.watchProgram(id, result.executable);
    } catch (error) {
      await this.stop();
      if (error === "no-terminal") {
        await message(i18n.t.run.noTerminal, { title: "cbit", kind: "warning" });
        return;
      }
      await message(`${t.failed}\n\n${error instanceof Error ? error.message : error}`, {
        title: "cbit",
        kind: "error",
      });
    }
  }

  /**
   * Without breakpoints the program would run to the end and close, which looks like nothing
   * happened. True: stop at main; false: debug anyway; null: cancelled.
   */
  private async askWithoutBreakpoints(): Promise<boolean | null> {
    if (workspace.hasBreakpoints()) return false;
    const t = i18n.t.debug;
    const answer = await message(t.noBreakpoints, {
      title: "cbit",
      kind: "info",
      buttons: { yes: t.startAtMain, no: t.debugAnyway, cancel: i18n.t.dialogs.cancel },
    });
    if (answer === t.startAtMain) return true;
    return answer === t.debugAnyway ? false : null;
  }

  /** Projects choose their flags; without -g gdb can't show lines or variables. */
  private async ensureDebugInfo(): Promise<boolean> {
    const current = project.current;
    if (!current) return true; // single files are always built with -g
    const settings = await invoke<{ flags: string[] }>("read_project_settings", { file: current.file });
    if (settings.flags.some((flag) => /^-g(gdb)?\d?$/.test(flag))) return true;
    const t = i18n.t.debug;
    const answer = await message(t.needsDebugInfo, {
      title: "cbit",
      kind: "info",
      buttons: { ok: t.turnOnAndDebug, cancel: i18n.t.dialogs.cancel },
    });
    if (answer !== t.turnOnAndDebug) return false;
    await invoke("write_project_settings", {
      file: current.file,
      settings: { ...settings, flags: [...settings.flags, "-g"] },
    });
    await workspace.reloadFromDisk(current.file);
    return true;
  }

  async continue() {
    if (this.status === "paused") await this.trySend("-exec-continue");
  }

  async next() {
    if (this.status === "paused") await this.trySend("-exec-next");
  }

  async stepInto() {
    if (this.status === "paused") await this.trySend("-exec-step");
  }

  /** In main there's nowhere to return to: then it's just the next line. */
  async stepOut() {
    if (this.status !== "paused") return;
    if (!(await this.trySend("-exec-finish"))) await this.next();
  }

  /** F4: runs until the line under the cursor, starting the program if needed. */
  async runToCursor() {
    const location = workspace.cursorLocation();
    if (!location) return;
    if (this.status === "idle") return this.start(location);
    if (this.status !== "paused") return;
    await this.trySend(`-break-insert -t -f --source ${quote(location.path)} --line ${location.line}`);
    await this.continue();
  }

  async stop() {
    if (!this.active) return;
    if (this.attached) {
      // gdb isn't reading commands while the program runs: end the program first.
      this.ending = true;
      await terminal.closeDebugger({ stopped: true });
      await invoke("debug_stop");
    } else {
      await invoke("debug_stop");
      await terminal.closeDebugger({ stopped: true });
    }
    this.reset();
  }

  /** The value of an expression in the selected function, for hovering a variable. */
  async evaluate(expression: string): Promise<string | null> {
    if (this.status !== "paused") return null;
    const reply = await this.trySend(`-data-evaluate-expression ${quote(expression)}`);
    return reply?.results.value ?? null;
  }

  async selectFrame(level: number) {
    if (this.status !== "paused" || !this.frames[level]) return;
    this.selectedFrame = level;
    await this.trySend(`-stack-select-frame ${level}`);
    const frame = this.frames[level];
    await workspace.showDebugLine(frame.path && frame.line ? { path: frame.path, line: frame.line } : null);
    await this.loadVariables(frame);
  }

  async toggle(variable: Variable) {
    const open = !this.expanded[variable.key];
    this.expanded[variable.key] = open;
    if (open && !this.children[variable.handle]) {
      await this.loadChildren(variable);
      this.rememberValues();
    }
  }

  /** gdb gets the editor's breakpoints: new ones inserted, removed ones deleted. */
  private async syncBreakpoints() {
    const wanted = new Set<string>();
    for (const { path, lines } of workspace.breakpoints()) {
      for (const line of lines) wanted.add(`${path}\n${line}`);
    }
    for (const [key, number] of [...this.inserted]) {
      if (wanted.has(key)) continue;
      await this.trySend(`-break-delete ${number}`);
      this.inserted.delete(key);
    }
    for (const key of wanted) {
      if (this.inserted.has(key)) continue;
      const [path, line] = key.split("\n");
      const reply = await this.trySend(`-break-insert -f --source ${quote(path)} --line ${line}`);
      const number = reply?.results.bkpt?.number;
      if (number) this.inserted.set(key, number);
    }
  }

  private onRecord(record: MiRecord) {
    if (record.kind !== "exec") return;
    if (record.class === "running") {
      this.status = "running";
      this.signal = null;
      workspace.showDebugLine(null);
    } else if (record.class === "stopped") {
      this.stopped(record.results);
    }
  }

  private async stopped(results: Results) {
    if (this.ending) return;
    const reason: string = results.reason ?? "";
    if (reason === "exited" || reason === "exited-normally") {
      // gdb writes the exit code in octal.
      terminal.debugFinished(reason === "exited" ? parseInt(results["exit-code"] ?? "0", 8) : 0);
      await this.finish();
      return;
    }
    // Closing the program's terminal window hangs it up: that ends the session too.
    if (reason === "exited-signalled" || results["signal-name"] === "SIGHUP") {
      await this.stop();
      return;
    }
    this.trace(`stopped ${reason} ${results["signal-name"] ?? ""} attaching ${this.attaching}`);
    if (this.attaching) {
      if (results["signal-name"] === "SIGTRAP") {
        this.trapped = true;
        this.drained?.();
      }
      return;
    }
    const frames = await this.loadFrames(results.frame);
    // Windows stops an attached program once more, in a thread of its own (DbgBreakPoint).
    if (this.attached && results["signal-name"] === "SIGTRAP" && !frames[0]?.path) {
      await this.trySend("-exec-continue");
      return;
    }
    const stepping = reason === "end-stepping-range" || reason === "function-finished";
    if (stepping && !frames[0]?.path) {
      // A step went into code whose source isn't here (libc): go back to the student's code, or,
      // past the end of main, let the program end.
      await this.trySend(frames.some((frame) => frame.path) ? "-exec-finish" : "-exec-continue");
      return;
    }
    if (this.attached) await this.syncBreakpoints();
    this.status = "paused";
    this.signal = reason === "signal-received" ? (results["signal-meaning"] ?? results["signal-name"] ?? null) : null;
    this.frames = frames;
    // A crash inside scanf is the student's call to scanf: show that one.
    const shown = Math.max(0, frames.findIndex((frame) => frame.path));
    this.selectedFrame = shown;
    if (shown > 0) await this.trySend(`-stack-select-frame ${shown}`);
    const selected = frames[shown];
    await workspace.showDebugLine(selected?.path && selected.line ? { path: selected.path, line: selected.line } : null);
    await this.loadVariables(selected);
  }

  /** libc can come with debugging information but without its source: those frames get no path. */
  private async loadFrames(fallback: Results | undefined): Promise<Frame[]> {
    const stack = await this.trySend("-stack-list-frames");
    let frames = ((stack?.results.stack ?? []) as Results[]).map(toFrame);
    if (frames.length === 0 && fallback) frames = [toFrame(fallback)];
    const paths = [...new Set(frames.flatMap((frame) => (frame.path ? [frame.path] : [])))];
    const existing = new Set(await invoke<string[]>("existing_files", { paths }));
    return frames.map((frame) => (frame.path && existing.has(frame.path) ? frame : { ...frame, path: null }));
  }

  /** Watches belong to the project (or the single file), across sessions. */
  private get watchScope(): string | null {
    return project.current?.root ?? this.target;
  }

  get watchExpressions(): string[] {
    const scope = this.watchScope;
    const stored = scope ? settings.values.watches[scope] : undefined;
    return Array.isArray(stored) ? stored.filter((item) => typeof item === "string") : [];
  }

  async addWatch(expression: string) {
    const text = expression.trim();
    const scope = this.watchScope;
    if (!text || !scope || this.watchExpressions.includes(text)) return;
    await settings.set("watches", { ...settings.values.watches, [scope]: [...this.watchExpressions, text] });
    if (this.status === "paused") await this.reloadWatches();
  }

  async removeWatch(expression: string) {
    const scope = this.watchScope;
    if (!scope) return;
    const rest = this.watchExpressions.filter((item) => item !== expression);
    const watches = { ...settings.values.watches };
    if (rest.length) watches[scope] = rest;
    else delete watches[scope];
    await settings.set("watches", watches);
    this.watches = this.watches.filter((watch) => watch.name !== expression);
  }

  private async reloadWatches() {
    for (const watch of this.watches) if (!watch.error) await this.trySend(`-var-delete ${watch.handle}`);
    this.watches = await this.createWatches();
    await this.loadExpanded(this.watches);
    this.rememberValues();
  }

  /** Evaluated in the selected function, like the locals: a name means that function's variable. */
  private async createWatches(): Promise<Variable[]> {
    const watches: Variable[] = [];
    for (const expression of this.watchExpressions) {
      const key = `watch/${expression}`;
      const created = await this.trySend(`-var-create - * ${quote(expression)}`);
      // A call to a function without debugging information (strlen) comes back as a void.
      if (created && created.results.type !== "void") {
        watches.push(this.toVariable(created.results, expression, key));
        continue;
      }
      if (created) await this.trySend(`-var-delete ${created.results.name}`);
      const error = await this.whyNot(expression);
      watches.push({ handle: key, name: expression, value: "", type: "", expandable: false, changed: false, key, error });
    }
    return watches;
  }

  /** -var-create only says it failed; evaluating the expression says why. */
  private async whyNot(expression: string): Promise<string> {
    let message = "";
    try {
      await this.send(`-data-evaluate-expression ${quote(expression)}`);
    } catch (error) {
      message = error instanceof Error ? error.message : String(error);
    }
    const t = i18n.t.debug;
    const missing = /^No symbol "(.+)" in current context\.$/.exec(message);
    if (missing) return format(t.noSymbol, { name: missing[1] });
    const unknown = /^'(.+)' has unknown return type/.exec(message);
    if (unknown) return format(t.unknownReturn, { name: unknown[1] });
    return message || t.cantEvaluateHere;
  }

  /** The selected function's arguments and locals, and the watches, recreated at every pause. */
  private async loadVariables(frame: Frame | undefined) {
    for (const variable of this.variables) await this.trySend(`-var-delete ${variable.handle}`);
    for (const watch of this.watches) if (!watch.error) await this.trySend(`-var-delete ${watch.handle}`);
    this.variables = [];
    this.watches = [];
    this.children = {};
    const list = await this.trySend("-stack-list-variables --no-values");
    // A name declared again in an inner block shows once: gdb would give both the same value.
    const names = [...new Set(((list?.results.variables ?? []) as Results[]).map((v) => v.name as string))];
    const scope = frame?.func ?? "";
    const variables: Variable[] = [];
    for (const name of names) {
      const created = await this.trySend(`-var-create - * ${quote(name)}`);
      if (created) variables.push(this.toVariable(created.results, name, `${scope}/${name}`));
    }
    this.variables = variables;
    this.watches = await this.createWatches();
    await this.loadExpanded([...this.watches, ...variables]);
    this.rememberValues();
  }

  private toVariable(results: Results, name: string, key: string): Variable {
    const value: string = results.value ?? "";
    const before = this.previous.get(key);
    return {
      handle: results.name,
      name,
      value,
      type: results.type ?? "",
      expandable: Number(results.numchild ?? 0) > 0 || results.dynamic === "1",
      changed: before !== undefined && before !== value,
      key,
    };
  }

  private async loadChildren(parent: Variable) {
    const reply = await this.trySend(`-var-list-children --all-values ${parent.handle} 0 ${MAX_CHILDREN}`);
    const children: Variable[] = [];
    for (const child of (reply?.results.children ?? []) as Results[]) {
      // C++ groups members under public/private/protected, which have no value of their own.
      if (/^(public|private|protected)$/.test(child.exp) && !child.type) {
        const group = this.toVariable(child, child.exp, `${parent.key}/${child.exp}`);
        await this.loadChildren(group);
        children.push(...(this.children[group.handle] ?? []));
        continue;
      }
      const label = childLabel(child.exp);
      children.push(this.toVariable(child, label, `${parent.key}/${label}`));
    }
    this.children = { ...this.children, [parent.handle]: children };
  }

  private async loadExpanded(variables: Variable[]) {
    for (const variable of variables) {
      if (!variable.expandable || !this.expanded[variable.key]) continue;
      await this.loadChildren(variable);
      await this.loadExpanded(this.children[variable.handle] ?? []);
    }
  }

  private rememberValues() {
    const visit = (variables: Variable[]) => {
      for (const variable of variables) {
        this.previous.set(variable.key, variable.value);
        visit(this.children[variable.handle] ?? []);
      }
    };
    visit(this.variables);
    visit(this.watches);
  }

  /** The program ended or gdb did: clean up, leaving the program's output in the terminal. */
  private async finish() {
    await invoke("debug_stop");
    await terminal.closeDebugger();
    this.reset();
  }

  /**
   * Ends the session if the program disappears without gdb saying so. On Windows, closing its
   * console with the X while it's paused kills it, and gdb only notices on the next step.
   */
  private watchProgram(id: number, executable: string) {
    let seen = false;
    let checking = false;
    clearInterval(this.watchTimer);
    this.watchTimer = setInterval(async () => {
      if (checking || id !== this.sessionId || !this.active) return;
      checking = true;
      const running = await invoke<boolean>("is_program_running", { executable });
      if (running) seen = true;
      // A program that just ended normally is reported by gdb within moments: give it that time.
      if (seen && !running) await new Promise((resolve) => setTimeout(resolve, 500));
      checking = false;
      if (seen && !running && id === this.sessionId && this.active) await this.stop();
    }, 1000);
  }

  private reset() {
    clearInterval(this.watchTimer);
    this.status = "idle";
    this.target = null;
    this.frames = [];
    this.variables = [];
    this.watches = [];
    this.children = {};
    this.signal = null;
    this.attaching = this.attached = this.ending = false;
    this.drained = null;
    this.trapped = false;
    this.inserted.clear();
    this.previous.clear();
    workspace.showDebugLine(null);
  }
}

export const debug = new Debugger();

/** Shown in the panel's header: where the program is, or what it's doing. */
export function statusText(): string {
  const t = i18n.t.debug;
  if (debug.status === "starting") return t.starting;
  if (debug.status === "running") return t.running;
  if (debug.signal) return format(t.signal, { meaning: debug.signal });
  const frame = debug.frames[debug.selectedFrame];
  if (!frame) return "";
  if (frame.file && frame.line) return format(t.pausedAt, { file: frame.file.split(/[\\/]/).pop()!, line: frame.line });
  return format(t.pausedNoSource, { func: frame.func });
}
