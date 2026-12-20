import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { notice } from "$lib/notice.svelte";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { exit } from "@tauri-apps/plugin-process";
import { build } from "$lib/build/build.svelte";
import { project } from "$lib/project/project.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { workspace } from "$lib/editor/workspace.svelte";
import { presentation } from "$lib/presentation.svelte";

export type ExamInfo = {
  path: string;
  title: string;
  subtitle: string;
  start: string;
  end: string;
  now: string;
  status: "waiting" | "open" | "ended";
  started: string | null;
  finished: string | null;
  code: string | null;
  projectFile: string;
  projectName: string;
  deliveryNote: string;
  idLabel: string;
  showCode: boolean;
};

export type Finished = { zip: string; code: string; finished: string };

/** "2027-04-20 19:00" as a local date. */
export function parseTime(text: string): Date {
  const [date, time = "0:0:0"] = text.split(" ");
  const [y, m, d] = date.split("-").map(Number);
  const [h, min, s = 0] = time.split(":").map(Number);
  return new Date(y, m - 1, d, h, min, s);
}

/** "19:00" */
export function clock(text: string | null): string {
  return text?.split(" ")[1]?.slice(0, 5) ?? "";
}

class ExamState {
  /** The exam on screen: the start screen while not `active`, the exam itself after. */
  info = $state.raw<ExamInfo | null>(null);
  active = $state(false);
  /** Shown in place of the start screen when the .cbitexam can't be used. */
  error = $state<string | null>(null);
  finishing = $state(false);
  /** Opened from cbit's own Open dialog (a teacher trying it out): leaving just goes back. */
  openedHere = $state(false);
  finished = $state.raw<Finished | null>(null);
  lastBuild = $state.raw<{ time: Date; ok: boolean } | null>(null);
  private stopListening: UnlistenFn | null = null;

  /** True when cbit opened as an exam: the start screen takes over. */
  async detect(): Promise<boolean> {
    if (!isTauri()) return false;
    const path = await invoke<string | null>("exam_find").catch(() => null);
    if (!path) return false;
    await this.load(path);
    return true;
  }

  /** A .cbitexam picked in the Open dialog. */
  async openFile(path: string) {
    this.openedHere = true;
    await this.load(path);
  }

  async load(path: string) {
    try {
      this.info = await invoke<ExamInfo>("exam_load", { path });
      this.error = null;
    } catch (error) {
      this.info = null;
      this.error = String(error);
    }
  }

  /** Returns an error code, or null once the exam is on. */
  /** `late`: after the end time, as agreed with the teacher; it goes into the log. */
  async start(late = false): Promise<string | null> {
    if (!this.info) return "exam-unreadable";
    try {
      this.info = await invoke<ExamInfo>("exam_start", { path: this.info.path, lateAllowed: late });
    } catch (error) {
      return String(error);
    }
    this.active = true;
    settings.examLocked = true;
    if (presentation.active) await presentation.toggle();
    this.stopListening ??= await listen<{ program: string; title: string }>("exam://closed", (event) =>
      notice.show(format(i18n.t.exam.closed, { name: event.payload.title || event.payload.program })),
    );
    // Whatever was copied before the exam stays out of it.
    await navigator.clipboard?.writeText("").catch(() => {});
    if (project.current) await project.close();
    await project.open(this.info.projectFile, { remember: false });
    return null;
  }

  /** Leaving from the start screen: noted in the log. */
  async quit() {
    if (this.openedHere) {
      this.info = null;
      this.error = null;
      this.openedHere = false;
      return;
    }
    if (this.info) await invoke("exam_quit", { path: this.info.path }).catch(() => {});
    await exit(0);
  }

  /** After handing in, there's nothing left to do in cbit. */
  async close() {
    await exit(0);
  }

  /** Returns an error code, or null when the .zip is ready. */
  async finish(id: string, lastName: string, firstName: string, note: string): Promise<string | null> {
    if (!(await workspace.saveAll((path) => project.contains(path)))) return "exam-unsaved";
    try {
      this.finished = await invoke<Finished>("exam_finish", { id, lastName, firstName, note });
    } catch (error) {
      return String(error);
    }
    this.active = false;
    return null;
  }

  /** cbit is closing mid-exam: noted, so edits made before it opens again show in the log. */
  async suspend() {
    if (this.active) await invoke("exam_suspend").catch(() => {});
  }
}

export const exam = new ExamState();

build.afterBuild = (ok) => {
  if (!exam.active) return;
  exam.lastBuild = { time: new Date(), ok };
  invoke("exam_build", { ok }).catch(() => {});
};

export { examErrorText } from "./errors";
