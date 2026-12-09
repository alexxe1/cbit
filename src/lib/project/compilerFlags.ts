export const WARNING_FLAGS = ["-Wall", "-Wextra", "-Werror"] as const;
export type WarningFlag = (typeof WARNING_FLAGS)[number];
export const C_STANDARDS = ["c89", "c99", "c11", "c17", "c23"] as const;
export const C_STANDARD_LABELS: Record<string, string> = {
  c89: "C89 (ANSI)",
  c99: "C99",
  c11: "C11",
  c17: "C17",
  c23: "C23",
};
export const CPP_STANDARDS = ["c++11", "c++14", "c++17", "c++20", "c++23"] as const;
const DEBUG_FLAG = "-g";

/** The .cbit's `flags`, as the project settings dialog shows them. */
export type FlagChoices = {
  warnings: WarningFlag[];
  /** "" = gcc's default. */
  standard: string;
  /** The C++ standard, "" = g++'s default. Each compiler only gets its own standard. */
  cppStandard: string;
  debug: boolean;
  /** Everything the dialog has no control for, so hand-written flags survive a save. */
  other: string;
};

/**
 * Splits typed options the way a shell does: spaces separate them, quotes keep spaces inside one
 * (-DTITLE="a b"). gcc never has a space inside a comma list, so "-fsanitize=address, undefined"
 * stays one option.
 */
export function splitArgs(text: string): string[] {
  const args: string[] = [];
  let current = "";
  let started = false;
  let quote: string | null = null;
  for (let i = 0; i < text.length; i++) {
    const char = text[i];
    if (quote) {
      if (char === quote) quote = null;
      else if (char === "\\" && quote === '"' && (text[i + 1] === '"' || text[i + 1] === "\\")) current += text[++i];
      else current += char;
    } else if (char === '"' || char === "'") {
      quote = char;
      started = true;
    } else if (/\s/.test(char)) {
      if (started) args.push(current);
      current = "";
      started = false;
    } else {
      current += char;
      started = true;
    }
  }
  if (started) args.push(current);
  return args.reduce<string[]>((joined, arg) => {
    if (joined.at(-1)?.endsWith(",")) joined[joined.length - 1] += arg;
    else joined.push(arg);
    return joined;
  }, []);
}

/** The reverse of splitArgs, for showing saved options in the text field. */
export function quoteArg(arg: string): string {
  return /[\s"']/.test(arg) ? `"${arg.replace(/["\\]/g, "\\$&")}"` : arg;
}

export function splitFlags(flags: string[]): FlagChoices {
  const choices: FlagChoices = { warnings: [], standard: "", cppStandard: "", debug: false, other: "" };
  const other: string[] = [];
  for (const flag of flags) {
    const standard = /^-std=(.+)$/.exec(flag);
    if ((WARNING_FLAGS as readonly string[]).includes(flag)) choices.warnings.push(flag as WarningFlag);
    else if (flag === DEBUG_FLAG) choices.debug = true;
    else if (standard && (C_STANDARDS as readonly string[]).includes(standard[1])) choices.standard = standard[1];
    else if (standard && (CPP_STANDARDS as readonly string[]).includes(standard[1])) choices.cppStandard = standard[1];
    else other.push(flag);
  }
  choices.other = other.map(quoteArg).join(" ");
  return choices;
}

export function joinFlags(choices: FlagChoices): string[] {
  return [
    ...WARNING_FLAGS.filter((flag) => choices.warnings.includes(flag)),
    ...(choices.standard ? [`-std=${choices.standard}`] : []),
    ...(choices.cppStandard ? [`-std=${choices.cppStandard}`] : []),
    ...(choices.debug ? [DEBUG_FLAG] : []),
    ...splitArgs(choices.other),
  ];
}
