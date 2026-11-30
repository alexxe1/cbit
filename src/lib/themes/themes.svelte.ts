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

/** Read by the loading screen in app.html, before any of the app's code has loaded. */
export const BOOT_COLORS_KEY = "cbit.boot-colors";

function rememberForNextStart(theme: Theme) {
  const { bg, surface, border, hover } = theme.ui;
  try {
    localStorage.setItem(BOOT_COLORS_KEY, JSON.stringify({ bg, surface, border, hover, kind: theme.kind }));
  } catch {
    // Without storage the loading screen uses the default theme's colors.
  }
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
    rememberForNextStart(theme);
  }

  add(file: ThemeFile) {
    const theme = completeTheme(file);
    this.available = [...this.available.filter((t) => t.id !== theme.id), theme];
  }
}

export const themes = new Themes();
