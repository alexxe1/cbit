import { format, i18n } from "$lib/i18n/i18n.svelte";

/** "exam-time:20/04" -> the translated message, with the detail in it. Other errors stay as they are. */
export function examErrorText(error: unknown): string {
  const text = String(error);
  const [code, ...rest] = text.split(":");
  const errors = i18n.t.exam.errors as Record<string, string>;
  // "exam-syntax:3:expected `=`": the line comes first.
  const line = code === "exam-syntax" ? (rest.shift() ?? "") : "";
  return code in errors ? format(errors[code], { detail: rest.join(":"), line }) : text;
}
