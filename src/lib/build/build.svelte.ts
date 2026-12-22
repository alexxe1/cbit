import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { workspace } from "$lib/editor/workspace.svelte";
import { languageServer } from "$lib/editor/languageServer.svelte";
import type { Diagnostic } from "$lib/editor/diagnostics";
import { bottomPanel } from "$lib/panel.svelte";
import { joinPath, project } from "$lib/project/project.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { terminal } from "$lib/terminal.svelte";
import { tick } from "svelte";

type BuildResult = {
  success: boolean;
  exitCode: number | null;
  command: string;
  output: string;
  executable: string;
  durationMs: number;
  diagnostics: Diagnostic[];
  upToDate: boolean;
};

export type BuildStatus = "idle" | "building" | "succeeded" | "failed";

/** Last line of the build log. */
export type Summary = { kind: "success" | "warning" | "error"; text: string };

const COMPILER_NOT_FOUND = "compiler-not-found";

const WATCH_INTERVAL_MS = 1000;

function isSource(name: string): boolean {
  return /\.(c|cc|cpp|cxx|c\+\+)$/i.test(name);
}
const STARTUP_GRACE_MS = 3000;

class Build {
  status = $state<BuildStatus>("idle");
  durationMs = $state(0);
  command = $state("");
  output = $state("");
  summary = $state<Summary | null>(null);
  diagnostics = $state.raw<Diagnostic[]>([]);
  /** The "popup" error display: a summary card after a build with problems. */
  popupOpen = $state(false);
  errorCount = $derived(this.diagnostics.filter((d) => d.severity === "error").length);
  warningCount = $derived(this.diagnostics.filter((d) => d.severity === "warning").length);

  /** undefined while unknown, null if gcc isn't installed. */
  compilerVersion = $state<string | null | undefined>(undefined);
  /** The program from the last build: what Stop closes and what a rebuild would overwrite. */
  private executable: string | null = null;
  /** Whether the program from the last Run is still running (it waiting for a key doesn't count). */
  running = $state(false);
  private watch = 0;

  /** Runs before every build (the debugger stops, so the program can be replaced). */
  beforeBuild: (() => Promise<void>) | null = null;
  /** Runs after every build, with whether it succeeded. */
  afterBuild: ((ok: boolean) => void) | null = null;

  /** There's a project, or the active tab is a C or C++ source file. */
  get canBuild(): boolean {
    return !!project.current || isSource(workspace.active?.name ?? "");
  }

  /** What gcc and g++ use without -std, e.g. "C17"; null if unknown. */
  defaultStandards = $state<{ c: string | null; cpp: string | null }>({ c: null, cpp: null });

  async detectCompiler() {
    this.compilerVersion = await invoke<string | null>("compiler_version");
    if (this.compilerVersion) this.defaultStandards = await invoke("default_standards");
  }

  /** Builds the active file and, if that works, runs it in its own terminal window. */
  async runActive() {
    const result = await this.buildActive();
    if (!result) return;

    const t = i18n.t.run;
    const name = result.executable.split(/[\\/]/).pop() ?? result.executable;
    if (settings.runIn === "integrated") {
      bottomPanel.show("terminal");
      await tick(); // the tab shows the terminal, which then knows its size
      try {
        await terminal.run(result.executable);
      } catch (error) {
        await message(`${format(t.failed, { name })}\n\n${error}`, { kind: "error", title: "cbit" });
      }
      return;
    }
    try {
      // The new window replaces the ones from earlier runs, which only show old output now.
      await invoke("stop_program", { executable: result.executable });
      await invoke("run_program", {
        executable: result.executable,
        finished: t.finished,
        pressKey: t.pressAnyKey,
      });
      this.watchProgram(result.executable);
    } catch (error) {
      const reason =
        error === "no-terminal" ? t.noTerminal : error === "unsupported" ? t.unsupported : String(error);
      await message(`${format(t.failed, { name })}\n\n${reason}`, { kind: "error", title: "cbit" });
    }
  }

  /** Closes the program from the last build if it's still running. */
  async stop() {
    await terminal.stop();
    this.watch++;
    this.running = false;
    if (this.executable) await invoke("stop_program", { executable: this.executable });
  }

  /** The program runs in a terminal cbit doesn't control, so it checks on it every second. */
  private async watchProgram(executable: string) {
    const watch = ++this.watch;
    const started = Date.now();
    this.running = true;
    while (watch === this.watch) {
      await new Promise((resolve) => setTimeout(resolve, WATCH_INTERVAL_MS));
      const running = await invoke<boolean>("is_program_running", { executable });
      // The terminal takes a moment to open and start the program.
      if (!running && Date.now() - started > STARTUP_GRACE_MS) break;
    }
    if (watch === this.watch) this.running = false;
  }

  /**
   * A program that's still running can't be overwritten on Windows, so the build would fail.
   * Asks to close it first. Returns false if the user cancels.
   */
  private async closeRunningProgram(): Promise<boolean> {
    if (!this.executable || !(await invoke<boolean>("is_program_running", { executable: this.executable }))) {
      return true;
    }
    const t = i18n.t.run;
    const name = this.executable.split(/[\\/]/).pop() ?? this.executable;
    const answer = await message(format(t.stillRunning, { name }), {
      title: "cbit",
      kind: "warning",
      buttons: { ok: t.closeAndBuild, cancel: i18n.t.dialogs.cancel },
    });
    if (answer !== t.closeAndBuild) return false;
    await this.stop();
    // The system needs a moment to release the file after the process ends.
    for (let i = 0; i < 10; i++) {
      if (!(await invoke<boolean>("is_program_running", { executable: this.executable }))) break;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    return true;
  }

  /**
   * Builds the open project, or the active file when there's no project.
   * Projects only recompile what changed, unless `clean` (Rebuild all).
   * Returns the result if it built, otherwise null.
   */
  async buildActive({ clean = false } = {}): Promise<BuildResult | null> {
    if (this.status === "building") return null;
    await this.beforeBuild?.();
    if (project.current) return this.buildProject(project.current.file, project.current.root, clean);
    const t = i18n.t.build;

    const doc = workspace.active;
    if (!doc) return null;
    if (!isSource(doc.name)) {
      this.fail(t.notCSource);
      return null;
    }
    if ((doc.dirty || doc.path === null) && !(await workspace.save(doc.id))) return null;
    if (doc.path === null) return null;
    if (!(await this.closeRunningProgram())) return null;

    this.status = "building";
    try {
      const result = await invoke<BuildResult>("build_file", { path: doc.path, cStandard: settings.values.cStandard });
      const dir = doc.path.slice(0, Math.max(doc.path.lastIndexOf("/"), doc.path.lastIndexOf("\\")) + 1);
      this.show(result, dir);
      return result.success ? result : null;
    } catch (error) {
      this.fail(this.errorText(error));
      return null;
    }
  }

  private async buildProject(file: string, root: string, clean: boolean): Promise<BuildResult | null> {
    if (!(await workspace.saveAll((path) => project.contains(path)))) return null;
    if (!(await this.closeRunningProgram())) return null;

    this.status = "building";
    try {
      const result = await invoke<BuildResult>("build_project", { file, clean });
      this.show(result, joinPath(root, ""));
      return result.success ? result : null;
    } catch (error) {
      this.fail(this.errorText(error));
      return null;
    }
  }

  private errorText(error: unknown): string {
    const t = i18n.t.build;
    if (error === COMPILER_NOT_FOUND) return t.compilerNotFound;
    if (error === "no-sources") return t.noSources;
    return String(error);
  }

  /** `dir` (ending in a separator) is cut from paths: "main.c" instead of "/home/ana/tp1/main.c". */
  private show(result: BuildResult, dir: string) {
    const t = i18n.t.build;
    this.executable = result.executable;
    const shorten = (text: string) => (dir ? text.replaceAll(dir, "") : text);

    this.status = result.success ? "succeeded" : "failed";
    this.afterBuild?.(result.success);
    this.durationMs = result.durationMs;
    this.command = shorten(result.command);
    this.output = shorten(result.output.trimEnd());
    this.diagnostics = result.diagnostics;
    // With clangd running, the editor already shows errors as you type; gcc's go to Problems.
    if (languageServer.status !== "ready") workspace.showDiagnostics(result.diagnostics);

    // The linker can't replace a program that's open (on Windows) or a read-only file.
    const locked = /cannot open output file (.+?): Permission denied/.exec(result.output);
    if (!result.success && locked) {
      const name = locked[1].split(/[\\/]/).pop() ?? locked[1];
      this.summary = { kind: "error", text: format(t.outputLocked, { name }) };
    } else if (!result.success) {
      this.summary = { kind: "error", text: format(t.failed, { code: result.exitCode ?? "?" }) };
    } else if (this.warningCount > 0) {
      this.summary = { kind: "warning", text: format(t.succeededWithWarnings, { count: this.warningCount }) };
    } else {
      this.summary = { kind: "success", text: result.upToDate ? t.upToDate : t.succeeded };
    }

    // Problems are what matter when there are any; otherwise confirm the clean build.
    const hasProblems = result.diagnostics.some((d) => d.severity !== "note");
    bottomPanel.show(hasProblems ? "problems" : "buildLog");
    this.popupOpen = hasProblems && settings.values.errorDisplay === "popup";
  }

  /** Another project: its build log and status aren't this one's. */
  forget() {
    this.status = "idle";
    this.durationMs = 0;
    this.command = "";
    this.output = "";
    this.summary = null;
    this.diagnostics = [];
    this.popupOpen = false;
  }

  /** For errors that happen before gcc runs (no compiler, wrong file type...). */
  private fail(message: string) {
    this.status = "failed";
    this.command = "";
    this.output = "";
    this.diagnostics = [];
    this.summary = { kind: "error", text: message };
    bottomPanel.show("buildLog");
  }
}

export const build = new Build();
