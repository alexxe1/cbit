import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { confirm } from "$lib/confirm.svelte";
import { i18n } from "$lib/i18n/i18n.svelte";
import { project } from "$lib/project/project.svelte";
import { pickFiles } from "$lib/fileDialogs";
import { examErrorText } from "$lib/exam/errors";
import type { Delivery } from "$lib/exam/review";

export type Mark = { grade: string; comment: string; done: boolean; ignored: boolean };
export type Student = { delivery: Delivery; folder: string; project: string | null; mark: Mark };
export type GradingView = { path: string; title: string; end: string; students: Student[] };

export const GRADING_EXTENSION = "cbitgrade";

const samePath = (a: string, b: string) =>
  a.replaceAll("\\", "/").toLowerCase() === b.replaceAll("\\", "/").toLowerCase();

/** Marks are written this long after the last keystroke. */
const SAVE_DELAY = 600;

/**
 * Grading mode: every delivery unpacked in a folder, a panel beside the code to go through
 * them, and the teacher's marks kept in a .cbitgrade file to go on another day.
 */
class Grading {
  view = $state<GradingView | null>(null);
  current = $state(-1);
  private pending = new Map<number, ReturnType<typeof setTimeout>>();

  get active() {
    return !!this.view;
  }

  async create(original: string, paths: string[], passphrase: string, folder: string): Promise<string | null> {
    try {
      this.view = await invoke<GradingView>("grading_create", { original, paths, passphrase, folder });
    } catch (error) {
      return String(error);
    }
    this.current = -1;
    return null;
  }

  async open(path: string) {
    try {
      this.view = await invoke<GradingView>("grading_open", { path });
      this.current = -1;
    } catch (error) {
      await message(examErrorText(error), { kind: "warning" });
    }
  }

  /** True if a grading file was opened. */
  async openDialog(): Promise<boolean> {
    const t = i18n.t.examTools;
    const [path] = await pickFiles({ filters: [{ name: t.gradingFiles, extensions: [GRADING_EXTENSION] }] });
    if (path) await this.open(path);
    return !!path && this.active;
  }

  /** Students that count: the ones not set aside. */
  get counted(): Student[] {
    return this.view?.students.filter((s) => !s.mark.ignored) ?? [];
  }

  private isStudentProject(file: string) {
    return !!this.view?.students.some((s) => s.project && samePath(s.project, file));
  }

  /** Another project means leaving grading: asked first, since it's easy to do by accident. */
  private async beforeOpen(file: string): Promise<boolean> {
    if (!this.view || this.isStudentProject(file)) return true;
    const t = i18n.t.examTools;
    const leave = await confirm.ask({
      title: t.leaveGradingTitle,
      message: t.leaveGrading,
      ok: t.leaveGradingOk,
      cancel: i18n.t.dialogs.cancel,
    });
    if (leave) await this.close();
    return leave && !this.view;
  }

  constructor() {
    project.beforeOpen = (file) => this.beforeOpen(file);
  }

  /** Opens the student's project in cbit, to read, build and run it. */
  async select(index: number) {
    const student = this.view?.students[index];
    if (!student) return;
    this.current = index;
    if (!student.project) {
      if (project.current) await project.close();
      return;
    }
    if (!project.current || !samePath(project.current.file, student.project)) await project.open(student.project, { remember: false, delivery: true });
  }

  mark(index: number, change: Partial<Mark>) {
    const student = this.view?.students[index];
    if (!this.view || !student) return;
    student.mark = { ...student.mark, ...change };
    const path = this.view.path;
    const mark = $state.snapshot(student.mark);
    clearTimeout(this.pending.get(index));
    this.pending.set(
      index,
      setTimeout(() => {
        this.pending.delete(index);
        invoke("grading_mark", { path, index, mark }).catch((error) =>
          message(examErrorText(error), { kind: "warning" }),
        );
      }, SAVE_DELAY),
    );
  }

  /** A spreadsheet with one row per student, next to the .cbitgrade. */
  async exportCsv(): Promise<string | null> {
    if (!this.view) return null;
    const t = i18n.t.examTools;
    // Spreadsheets in languages with a decimal comma expect a semicolon.
    const separator = (1.5).toLocaleString(i18n.code).includes(",") ? ";" : ",";
    const cell = (text: string) => (/[";,\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text);
    const rows = [[t.csvFile, t.csvId, t.csvLastName, t.csvFirstName, t.csvGrade, t.csvDone, t.csvComment]];
    for (const s of this.counted) {
      const finished = s.delivery.entries.findLast((e) => e.kind === "finished");
      rows.push([
        s.delivery.file,
        String(finished?.id ?? ""),
        String(finished?.last_name ?? ""),
        String(finished?.first_name ?? ""),
        s.mark.grade,
        s.mark.done ? t.csvYes : "",
        s.mark.comment,
      ]);
    }
    const text = rows.map((row) => row.map(cell).join(separator)).join("\r\n") + "\r\n";
    const path = this.view.path.replace(/\.cbitgrade$/i, ".csv");
    // With a BOM, Excel reads the accents right.
    await invoke("write_text_file", { path, contents: text, encoding: "utf-8-bom", crlf: false });
    return path;
  }

  async close() {
    for (const [index, timer] of this.pending) {
      clearTimeout(timer);
      const student = this.view?.students[index];
      if (this.view && student) {
        await invoke("grading_mark", { path: this.view.path, index, mark: $state.snapshot(student.mark) }).catch(
          () => {},
        );
      }
    }
    this.pending.clear();
    if (project.current && this.isStudentProject(project.current.file)) {
      if (!(await project.close())) return;
    }
    this.view = null;
    this.current = -1;
  }
}

export const grading = new Grading();
