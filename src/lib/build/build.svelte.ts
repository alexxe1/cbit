import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { workspace } from "$lib/editor/workspace.svelte";
import type { Diagnostic } from "$lib/editor/diagnostics";
import { bottomPanel } from "$lib/panel.svelte";

type BuildResult = {
  success: boolean;
  exitCode: number | null;
  command: string;
  output: string;
  executable: string;
  durationMs: number;
  diagnostics: Diagnostic[];
};

export type BuildStatus = "idle" | "building" | "succeeded" | "failed";

/** Last line of the build log. */
export type Summary = { kind: "success" | "warning" | "error"; text: string };

const COMPILER_NOT_FOUND = "compiler-not-found";

class Build {
  status = $state<BuildStatus>("idle");
  durationMs = $state(0);
  command = $state("");
  output = $state("");
  summary = $state<Summary | null>(null);
  diagnostics = $state.raw<Diagnostic[]>([]);
  errorCount = $derived(this.diagnostics.filter((d) => d.severity === "error").length);
  warningCount = $derived(this.diagnostics.filter((d) => d.severity === "warning").length);

  /** undefined while unknown, null if gcc isn't installed. */
  compilerVersion = $state<string | null | undefined>(undefined);

  async detectCompiler() {
    this.compilerVersion = await invoke<string | null>("compiler_version");
  }

  /** Builds the active file and, if that works, runs it in its own terminal window. */
  async runActive() {
    const result = await this.buildActive();
    if (!result) return;

    const t = i18n.t.run;
    const name = result.executable.split(/[\\/]/).pop() ?? result.executable;
    try {
      await invoke("run_program", {
        executable: result.executable,
        finished: t.finished,
        pressEnter: t.pressEnter,
      });
    } catch (error) {
      const reason =
        error === "no-terminal" ? t.noTerminal : error === "unsupported" ? t.unsupported : String(error);
      await message(`${format(t.failed, { name })}\n\n${reason}`, { kind: "error", title: "cbit" });
    }
  }

  /** Saves and compiles the active file. Returns the result if it built, otherwise null. */
  async buildActive(): Promise<BuildResult | null> {
    if (this.status === "building") return null;
    const t = i18n.t.build;

    const doc = workspace.active;
    if (!doc) return null;
    if (!/\.c$/i.test(doc.name)) {
      this.fail(t.notCSource);
      return null;
    }
    if ((doc.dirty || doc.path === null) && !(await workspace.save(doc.id))) return null;
    if (doc.path === null) return null;

    this.status = "building";
    try {
      const result = await invoke<BuildResult>("build_file", { path: doc.path });
      this.show(result, doc.path);
      return result.success ? result : null;
    } catch (error) {
      this.fail(error === COMPILER_NOT_FOUND ? t.compilerNotFound : String(error));
      return null;
    }
  }

  private show(result: BuildResult, sourcePath: string) {
    const t = i18n.t.build;
    // Show "main.c" instead of "/home/ana/tp1/main.c" in the log.
    const dir = sourcePath.slice(0, Math.max(sourcePath.lastIndexOf("/"), sourcePath.lastIndexOf("\\")) + 1);
    const shorten = (text: string) => (dir ? text.replaceAll(dir, "") : text);

    this.status = result.success ? "succeeded" : "failed";
    this.durationMs = result.durationMs;
    this.command = shorten(result.command);
    this.output = shorten(result.output.trimEnd());
    this.diagnostics = result.diagnostics;
    workspace.showDiagnostics(result.diagnostics);

    if (!result.success) {
      this.summary = { kind: "error", text: format(t.failed, { code: result.exitCode ?? "?" }) };
    } else if (this.warningCount > 0) {
      this.summary = { kind: "warning", text: format(t.succeededWithWarnings, { count: this.warningCount }) };
    } else {
      this.summary = { kind: "success", text: t.succeeded };
    }

    // Problems are what matter when there are any; otherwise confirm the clean build.
    const hasProblems = result.diagnostics.some((d) => d.severity !== "note");
    bottomPanel.show(hasProblems ? "problems" : "buildLog");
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
