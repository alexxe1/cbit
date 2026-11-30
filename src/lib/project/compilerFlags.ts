export const WARNING_FLAGS = ["-Wall", "-Wextra", "-Werror"] as const;
export type WarningFlag = (typeof WARNING_FLAGS)[number];
export const C_STANDARDS = ["c89", "c99", "c11", "c17"] as const;
const DEBUG_FLAG = "-g";

/** The .cbit's `flags`, as the project settings dialog shows them. */
export type FlagChoices = {
  warnings: WarningFlag[];
  /** "" = gcc's default. */
  standard: string;
  debug: boolean;
  /** Everything the dialog has no control for, so hand-written flags survive a save. */
  other: string;
};

export function splitFlags(flags: string[]): FlagChoices {
  const choices: FlagChoices = { warnings: [], standard: "", debug: false, other: "" };
  const other: string[] = [];
  for (const flag of flags) {
    const standard = /^-std=(.+)$/.exec(flag);
    if ((WARNING_FLAGS as readonly string[]).includes(flag)) choices.warnings.push(flag as WarningFlag);
    else if (flag === DEBUG_FLAG) choices.debug = true;
    else if (standard && (C_STANDARDS as readonly string[]).includes(standard[1])) choices.standard = standard[1];
    else other.push(flag);
  }
  choices.other = other.join(" ");
  return choices;
}

export function joinFlags(choices: FlagChoices): string[] {
  return [
    ...WARNING_FLAGS.filter((flag) => choices.warnings.includes(flag)),
    ...(choices.standard ? [`-std=${choices.standard}`] : []),
    ...(choices.debug ? [DEBUG_FLAG] : []),
    ...choices.other.split(/\s+/).filter(Boolean),
  ];
}
