import { chalkboard, notebook } from "./builtin";
import { SYNTAX_KEYS, UI_KEYS, type Theme, type ThemeFile } from "./types";

/** Fills in any missing colors from the built-in theme of the same kind. */
export function completeTheme(file: ThemeFile): Theme {
  const kind = file.kind === "light" ? "light" : "dark";
  const base = kind === "light" ? notebook : chalkboard;

  const ui = { ...base.ui };
  for (const key of UI_KEYS) {
    const color = file.ui?.[key];
    if (color) ui[key] = color;
  }

  const syntax = { ...base.syntax };
  for (const key of SYNTAX_KEYS) {
    const color = file.syntax?.[key];
    if (color) syntax[key] = color;
  }

  return { id: file.id, name: file.name, kind, ui, syntax };
}

function applyCssVariables(theme: Theme) {
  const root = document.documentElement;
  for (const key of UI_KEYS) {
    root.style.setProperty(`--${key}`, theme.ui[key]);
  }
  for (const key of SYNTAX_KEYS) {
    root.style.setProperty(`--syntax-${key}`, theme.syntax[key]);
  }
  root.style.colorScheme = theme.kind;
}

class Themes {
  // $state.raw: themes are never mutated in place, so deep proxies aren't needed.
  available = $state.raw<Theme[]>([chalkboard, notebook]);
  current = $state.raw<Theme>(chalkboard);

  constructor() {
    applyCssVariables(this.current);
  }

  setTheme(id: string) {
    const theme = this.available.find((t) => t.id === id);
    if (!theme) return;
    this.current = theme;
    applyCssVariables(theme);
  }

  add(file: ThemeFile) {
    const theme = completeTheme(file);
    this.available = [...this.available.filter((t) => t.id !== theme.id), theme];
  }
}

export const themes = new Themes();
