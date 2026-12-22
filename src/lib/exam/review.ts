import { format, i18n } from "$lib/i18n/i18n.svelte";
import { clock, parseTime } from "$lib/exam/exam.svelte";

export type Entry = { n: number; time: string; kind: string } & Record<string, unknown>;
export type Delivery = {
  file: string;
  exam: "same" | "different" | "missing";
  log: "ok" | "broken" | "missing";
  brokenLines: number;
  files: "same" | "different" | "unknown";
  code: string;
  rezipped: boolean;
  entries: Entry[];
  error: string | null;
};
export type Review = { title: string; end: string; deliveries: Delivery[] };

/** What the student wrote for the teacher when handing in. */
export function studentNote(d: Delivery): string {
  return String(finishedEntry(d)?.note ?? "");
}

/**
 * The same exam folder may have been used by an earlier student on that computer: what counts
 * is the last attempt, from the last fresh start.
 */
export function attempt(d: Delivery): Entry[] {
  const index = d.entries.findLastIndex((e) => e.kind === "started" && !e.resumed);
  return index < 0 ? d.entries : d.entries.slice(index);
}

export function finishedEntry(d: Delivery) {
  return d.entries.findLast((e) => e.kind === "finished");
}

export function studentName(d: Delivery) {
  const f = finishedEntry(d);
  // Without the log there's no name: the zip's, which the student also chose, at least tells them apart.
  return f
    ? `${f.last_name}, ${f.first_name} (${f.id})`
    : format(i18n.t.examTools.unknownStudent, { file: d.file.replace(/\.zip$/i, "") });
}

export function startedAt(d: Delivery) {
  return attempt(d)[0]?.kind === "started" ? attempt(d)[0].time : null;
}

/** "40123456_Perez_Juan.zip" against what was typed when finishing. */
function nameMismatch(d: Delivery) {
  const f = finishedEntry(d);
  if (!f) return false;
  const simple = (text: string) => text.normalize("NFD").replace(/[^a-zA-Z0-9]/g, "").toLowerCase();
  return simple(d.file.replace(/\.zip$/i, "")) !== simple(`${f.id}${f.last_name}${f.first_name}`);
}

/** Whole minutes past the end time when it was finished, or 0. */
function minutesLate(d: Delivery, end: string) {
  const f = finishedEntry(d);
  if (!f) return 0;
  return Math.max(0, Math.ceil((parseTime(f.time).getTime() - parseTime(end).getTime()) / 60000));
}

/** Everything worth a look, shown without opening the delivery. */
export function alerts(d: Delivery, end: string): string[] {
  const t = i18n.t.examTools;
  const list: string[] = [];
  if (d.error) list.push(format(t.reviewError, { error: d.error }));
  if (d.rezipped) list.push(t.alertRezipped);
  if (d.log === "missing") list.push(t.alertNoLog);
  if (d.exam === "missing") list.push(t.alertNoExam);
  for (const e of attempt(d)) {
    list.push(...warnings(e, end));
    if (e.kind === "not_closed") list.push(describe(e));
  }
  // Normally the exam's own (portable) cbit; another one, installed on the computer, shows here.
  const programs = new Set(attempt(d).flatMap((e) => (e.kind === "started" && e.program ? [String(e.program)] : [])));
  if (programs.size > 1) list.push(format(t.alertPrograms, { programs: [...programs].join(", ") }));
  const late = minutesLate(d, end);
  if (late) list.push(format(t.alertLate, { minutes: late }));
  if (nameMismatch(d)) list.push(t.nameMismatch);
  return list;
}

export const count = (d: Delivery, kind: string) => attempt(d).filter((e) => e.kind === kind).length;

export function describe(e: Entry): string {
  const t = i18n.t.examTools;
  const name = String(e.title || e.program || "");
  switch (e.kind) {
    case "started": {
      const text = e.resumed ? t.eventResumed : t.eventStarted;
      return e.program ? format(t.eventWithProgram, { text, version: String(e.version), program: String(e.program) }) : text;
    }
    case "quit":
      return t.eventQuit;
    case "suspended":
      return t.eventSuspended;
    case "closed":
      return format(e.forced ? t.eventForced : t.eventClosed, { name });
    case "not_closed":
      return format(t.eventNotClosed, { name });
    case "would_close":
      return format(t.eventWouldClose, { name });
    case "build":
      return e.ok ? t.eventBuildOk : t.eventBuildFailed;
    case "finished":
      return format(t.eventFinished, { name: `${e.last_name}, ${e.first_name}`, id: String(e.id), code: String(e.code) });
    default:
      return e.kind;
  }
}

/** Warnings that go under the event, in their own line. */
export function warnings(e: Entry, end: string): string[] {
  const t = i18n.t.examTools;
  if (e.kind !== "started") return [];
  const list: string[] = [];
  const changed = e.changed as string[];
  if (changed?.length) list.push(format(t.eventChanged, { names: changed.join(", ") }));
  if (e.late) list.push(format(t.eventLate, { time: clock(end) }));
  if (e.finished_before) list.push(format(t.eventFinishedBefore, { time: clock(String(e.finished_before)) }));
  return list;
}

export const checkMark = (ok: boolean) => (ok ? "✔" : "✘");

/** Something failed or deserves a look. */
export function hasProblems(d: Delivery, end: string): boolean {
  return d.exam !== "same" || d.log !== "ok" || d.files !== "same" || alerts(d, end).length > 0;
}

export type Change = {
  name: string;
  /** When cbit came back and found it changed. */
  time: string;
  before: string | null;
  after: string | null;
  /** Where `before` comes from: cbit closing, or a build when cbit didn't close cleanly. */
  beforeFrom: { kind: "suspended" | "build"; time: string } | null;
};

/** Files changed while cbit was closed, with the copy from before and the one found after. */
export function changesWhileClosed(d: Delivery): Change[] {
  const entries = attempt(d);
  return entries.flatMap((e, index) => {
    const changed = (e.changed as string[] | undefined) ?? [];
    if (e.kind !== "started" || !changed.length) return [];
    const after = (e.files as Record<string, string> | undefined) ?? {};
    return changed.map((name) => {
      const earlier = entries
        .slice(0, index)
        .findLast((x) => (x.kind === "suspended" || x.kind === "build") && name in (x.files as object));
      return {
        name,
        time: e.time,
        before: earlier ? (earlier.files as Record<string, string>)[name] : null,
        after: after[name] ?? null,
        beforeFrom: earlier ? { kind: earlier.kind as "suspended" | "build", time: earlier.time } : null,
      };
    });
  });
}
