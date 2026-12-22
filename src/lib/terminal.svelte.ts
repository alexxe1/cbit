import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { FitAddon } from "@xterm/addon-fit";
import type { Terminal } from "@xterm/xterm";
import { format, i18n } from "$lib/i18n/i18n.svelte";

export type DebugTerminal = { device: string | null; pid: number | null };

type Output = { id: number; data: number[] };
type Exit = { id: number; code: number | null; seconds: number };

function cssVariable(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

/** "Process returned 3 (0x3)", dimmed, so it doesn't look like the program's own output. */
function dim(text: string): string {
  return `\x1b[2m${text}\x1b[0m`;
}

/**
 * The Terminal tab: runs the program in a pseudo-terminal (see terminal.rs). The widget lives
 * here and not in the component, so the output survives while another tab is showing.
 */
class IntegratedTerminal {
  running = $state(false);
  private term: Terminal | null = null;
  private fit: FitAddon | null = null;
  private creating: Promise<Terminal> | null = null;
  /** Events carry the run's id, so late output from an earlier run is ignored. */
  private runId = 0;
  private stopped = false;
  private external = false;
  private listening: Promise<unknown> | null = null;

  /** xterm is loaded the first time it's needed: it's a large part of the app's code. */
  private widget(): Promise<Terminal> {
    this.creating ??= this.create();
    return this.creating;
  }

  private async create(): Promise<Terminal> {
    const [{ Terminal }, { FitAddon }] = await Promise.all([import("@xterm/xterm"), import("@xterm/addon-fit")]);
    const term = new Terminal({ convertEol: false, cursorBlink: true, scrollback: 5000 });
    this.fit = new FitAddon();
    term.loadAddon(this.fit);
    // F keys are cbit's (F7 steps in the debugger, F9 runs): the program never sees them.
    term.attachCustomKeyEventHandler((event) => !/^F\d+$/.test(event.key));
    term.onData((data) => {
      if (this.running) invoke("terminal_write", { data });
    });
    this.term = term;
    this.applyStyle();
    return term;
  }

  /** Shows the widget in `container` (moving it there if it was showing elsewhere). */
  async attach(container: HTMLElement) {
    const term = await this.widget();
    if (!container.isConnected) return;
    if (term.element) container.appendChild(term.element);
    else term.open(container);
    this.resize();
  }

  resize() {
    if (!this.term?.element?.isConnected || this.term.element.clientWidth === 0) return;
    this.fit?.fit();
    if (this.running) invoke("terminal_resize", { cols: this.term.cols, rows: this.term.rows });
  }

  /** Colors and font follow the app theme and the code font. */
  applyStyle() {
    if (!this.term) return;
    this.term.options.fontFamily = cssVariable("--font-mono");
    this.term.options.fontSize = 14;
    this.term.options.theme = {
      background: cssVariable("--surface"),
      foreground: cssVariable("--text"),
      cursor: cssVariable("--cursor"),
      selectionBackground: cssVariable("--selection"),
    };
    this.resize();
  }

  private listen() {
    this.listening ??= Promise.all([
      listen<Output>("terminal://output", (event) => {
        if (event.payload.id === this.runId) this.term?.write(new Uint8Array(event.payload.data));
      }),
      listen<Exit>("terminal://exit", (event) => {
        if (event.payload.id === this.runId) this.finished(event.payload);
      }),
    ]);
    return this.listening;
  }

  async run(executable: string) {
    if (!isTauri()) return;
    await this.listen();
    const term = await this.widget();
    term.reset();
    this.stopped = false;
    this.running = true;
    // Chosen before starting: a short program can finish before terminal_run returns.
    const id = ++this.runId;
    await invoke("terminal_run", { id, executable, cols: term.cols, rows: term.rows });
    term.focus();
  }

  /**
   * The debugged program's terminal: a window of its own (`external`) or this panel. On Unix gdb
   * starts the program on the returned device; on Windows the program is already started, paused,
   * and gdb attaches to `pid`. Neither (Windows, external): gdb opens a console window for it.
   */
  async openForDebugger(external: boolean, executable: string): Promise<DebugTerminal> {
    if (!isTauri()) return { device: null, pid: null };
    this.external = external;
    if (external) return { device: await invoke<string | null>("debug_terminal_open"), pid: null };
    await this.listen();
    const term = await this.widget();
    term.reset();
    this.stopped = false;
    const id = ++this.runId;
    const opened = await invoke<DebugTerminal>("terminal_open", { id, executable, cols: term.cols, rows: term.rows });
    this.running = opened.device !== null || opened.pid !== null;
    return opened;
  }

  /** gdb has attached to the paused program (Windows): let it run. */
  async resumeDebugged() {
    await invoke("terminal_resume");
    this.term?.focus();
  }

  /** The program the debugger ran has ended. */
  debugFinished(code: number) {
    const text = format(i18n.t.run.debugFinished, { code: String(code), hex: `0x${(code >>> 0).toString(16).toUpperCase()}` });
    if (this.external) {
      invoke("debug_terminal_finish", { message: `\n${text}\n${i18n.t.run.pressAnyKey}` });
      return;
    }
    if (!this.running) return;
    this.running = false;
    this.term?.write(`\r\n${dim(text)}\r\n`);
  }

  /** Closes the debugger's terminal (its program has ended or was stopped). */
  async closeDebugger({ stopped = false } = {}) {
    if (this.external) {
      // After debugFinished this does nothing: the window waits for a key.
      if (stopped) await invoke("debug_terminal_close");
      return;
    }
    if (stopped && this.running) this.term?.write(`\r\n${dim(i18n.t.run.stopped)}\r\n`);
    this.running = false;
    await invoke("terminal_stop");
  }

  /** Another project: its program stops and its output goes. */
  async forget() {
    await this.stop();
    this.term?.reset();
  }

  async stop() {
    if (!this.running) return;
    this.stopped = true;
    this.running = false;
    await invoke("terminal_stop");
    this.term?.write(`\r\n${dim(i18n.t.run.stopped)}\r\n`);
  }

  private finished({ code, seconds }: Exit) {
    this.running = false;
    if (this.stopped) return; // stop() already said so
    const exit = code ?? -1;
    const text = format(i18n.t.run.finished, {
      code: String(exit),
      hex: `0x${(exit >>> 0).toString(16).toUpperCase()}`,
      time: seconds.toFixed(3),
    });
    this.term?.write(`\r\n${dim(text)}\r\n`);
  }
}

export const terminal = new IntegratedTerminal();
