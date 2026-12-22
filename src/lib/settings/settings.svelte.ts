import { invoke, isTauri } from "@tauri-apps/api/core";
import { load, type Store } from "@tauri-apps/plugin-store";
import { i18n } from "$lib/i18n/i18n.svelte";
import { themes } from "$lib/themes/themes.svelte";
import { C_STANDARDS } from "$lib/project/compilerFlags";

/** The language of new projects and files. */
export type CodeLanguage = "c" | "cpp";

/** Where Run starts the program: its own console window, or the Terminal tab. */
export type RunIn = "external" | "integrated";

/** How compiler errors are shown in the editor. */
export type ErrorDisplay = "inline" | "panel" | "popup";

/** "custom" is a font installed on the system, named by the `customFont` setting. */
export type CodeFont = "atkinson" | "jetbrains" | "system" | "custom";

export const CODE_FONTS: Record<Exclude<CodeFont, "custom">, string> = {
  atkinson: '"Atkinson Hyperlegible Mono", monospace',
  jetbrains: '"JetBrains Mono", monospace',
  system: 'ui-monospace, "Cascadia Code", Consolas, "DejaVu Sans Mono", monospace',
};

/** The CSS font-family for a code font; an installed font falls back to the system's. */
export function codeFontStack(font: CodeFont, customFont: string): string {
  if (font !== "custom") return CODE_FONTS[font] ?? CODE_FONTS.atkinson;
  if (!customFont) return CODE_FONTS.system;
  return `"${customFont.replace(/["\\]/g, "")}", ${CODE_FONTS.system}`;
}

export type Settings = {
  theme: string;
  language: string;
  fontSize: number;
  codeFont: CodeFont;
  /** Family name of the installed font used when `codeFont` is "custom". */
  customFont: string;
  /** Programming ligatures (!= drawn as ≠), in fonts that have them. */
  ligatures: boolean;
  errorDisplay: ErrorDisplay;
  /** The .cbit file that was open when cbit closed. */
  lastProject: string | null;
  /** .cbit files, most recent first. */
  recentProjects: string[];
  /** True once the first-run wizard has been completed. */
  onboarded: boolean;
  /** Look for a new version when cbit starts. */
  checkUpdates: boolean;
  /** Language chosen last in the New dialog. */
  codeLanguage: CodeLanguage;
  runIn: RunIn;
  /** The C compiler to use; "" is automatic (the one that comes with cbit, or the system's gcc). */
  compiler: string;
  /** -std for new C projects and single files; "" leaves it to gcc. */
  cStandard: string;
  /** clang-format style for Format code, unless the project has its own .clang-format. */
  formatStyle: FormatStyle;
  /** Panel sizes in pixels, as the user dragged them. */
  sidebarWidth: number;
  bottomHeight: number;
  debugWidth: number;
  gradingWidth: number;
  /** The debugger's watch expressions, by project folder (or single file). */
  watches: Record<string, string[]>;
};

export const FORMAT_STYLES = ["Microsoft", "WebKit", "LLVM", "Google", "Mozilla", "GNU"] as const;
export type FormatStyle = (typeof FORMAT_STYLES)[number];

export const FONT_SIZE = { min: 10, max: 32, default: 15 };

/** `max` is a share of the window; +page.svelte caps the grid with the same numbers. */
export const PANEL_SIZES = {
  sidebarWidth: { min: 140, max: 0.4, default: 200 },
  bottomHeight: { min: 90, max: 0.6, default: 170 },
  debugWidth: { min: 200, max: 0.45, default: 260 },
  gradingWidth: { min: 260, max: 0.5, default: 360 },
} as const;
export type PanelSize = keyof typeof PANEL_SIZES;

const DEFAULTS: Settings = {
  theme: "chalkboard",
  language: "en",
  fontSize: FONT_SIZE.default,
  codeFont: "atkinson",
  customFont: "",
  // Off by default: a beginner who sees ≠ may not know to type !=.
  ligatures: false,
  errorDisplay: "inline",
  lastProject: null,
  recentProjects: [],
  onboarded: false,
  checkUpdates: true,
  codeLanguage: "c",
  // The program next to its code, and the debugger shows its output in the same place.
  runIn: "integrated",
  compiler: "",
  // What the courses' Code::Blocks projects use. gcc 15+ defaults to C23, where code such as
  // `typedef enum { false, true } bool;` no longer compiles.
  cStandard: "c99",
  // Braces on their own line and 4 spaces, as in Code::Blocks and the courses' notes.
  formatStyle: "Microsoft",
  sidebarWidth: PANEL_SIZES.sidebarWidth.default,
  bottomHeight: PANEL_SIZES.bottomHeight.default,
  debugWidth: PANEL_SIZES.debugWidth.default,
  gradingWidth: PANEL_SIZES.gradingWidth.default,
  watches: {},
};

const CHOICES: Partial<Record<keyof Settings, readonly string[]>> = {
  codeFont: [...Object.keys(CODE_FONTS), "custom"],
  errorDisplay: ["inline", "panel", "popup"],
  codeLanguage: ["c", "cpp"],
  runIn: ["external", "integrated"],
  cStandard: ["", ...C_STANDARDS],
  formatStyle: FORMAT_STYLES,
};

/** Keeps a stored value only if it's valid for that setting (the file is user-editable). */
function validated<K extends keyof Settings>(key: K, value: unknown): Settings[K] {
  const fallback = DEFAULTS[key];
  if (Array.isArray(fallback)) {
    const valid = Array.isArray(value) && value.every((item) => typeof item === "string");
    return (valid ? value : fallback) as Settings[K];
  }
  const sameType = typeof value === typeof fallback || (fallback === null && typeof value === "string");
  const choices = CHOICES[key];
  if (!sameType || (choices && !choices.includes(value as string))) return fallback;
  return value as Settings[K];
}

class SettingsState {
  values = $state<Settings>({ ...DEFAULTS });
  /** True once the saved settings are applied (the first-run wizard waits for it). */
  loaded = $state(false);
  /** Where user themes and translations live; null outside the app. */
  configFolder = $state<string | null>(null);
  /** Installed from Flathub: Flatpak brings the updates, and there's no terminal window to open. */
  flatpak = $state(false);
  /** The Windows .zip: a new version is downloaded by hand. */
  portable = $state(false);
  /** During an exam: programs always run inside cbit, and nothing reaches outside it. */
  examLocked = $state(false);
  private store: Store | null = null;

  /** Loads the saved settings (only inside the app; the browser keeps the defaults). */
  async load() {
    if (isTauri()) {
      const [flatpak, portable, store] = await Promise.all([
        invoke<boolean>("flatpak"),
        invoke<boolean>("portable"),
        load("settings.json", { autoSave: 300, defaults: {} }),
      ]);
      this.flatpak = flatpak;
      this.portable = portable;
      this.store = store;
      const saved = new Map(await store.entries());
      for (const key of Object.keys(DEFAULTS) as (keyof Settings)[]) {
        const value = saved.get(key);
        if (value !== undefined) (this.values as Record<string, unknown>)[key] = validated(key, value);
      }
    }
    this.apply();
    await this.applyCompiler();
    this.loaded = true;
  }

  private async applyCompiler() {
    if (isTauri()) await invoke("set_compiler", { path: this.values.compiler });
  }

  /** cbit installs its own updates: not from Flathub nor the portable .zip. */
  get selfUpdates(): boolean {
    return !this.flatpak && !this.portable;
  }

  /** Where Run starts programs. */
  get runIn(): RunIn {
    return this.flatpak || this.examLocked ? "integrated" : this.values.runIn;
  }

  async set<K extends keyof Settings>(key: K, value: Settings[K]) {
    this.values[key] = value;
    this.apply();
    if (key === "compiler") await this.applyCompiler();
    await this.store?.set(key, value);
  }

  zoom(step: number) {
    const size = Math.min(FONT_SIZE.max, Math.max(FONT_SIZE.min, this.values.fontSize + step));
    this.set("fontSize", size);
  }

  resetZoom() {
    this.set("fontSize", FONT_SIZE.default);
  }

  private apply() {
    const { theme, language, fontSize, codeFont, customFont, ligatures, errorDisplay } = this.values;
    themes.setTheme(theme);
    i18n.setLanguage(language);
    // The crash window runs as a separate process; it asks Rust which language to speak.
    if (isTauri()) invoke("set_ui_language", { language: i18n.code });
    const root = document.documentElement;
    root.style.setProperty("--text-code", `${fontSize}px`);
    root.style.setProperty("--font-mono", codeFontStack(codeFont, customFont));
    root.style.setProperty("--code-ligatures", ligatures ? "normal" : "none");
    root.style.setProperty("--code-features", ligatures ? '"calt" 1, "liga" 1' : '"calt" 0, "liga" 0');
    root.dataset.errorDisplay = errorDisplay;
  }
}

export const settings = new SettingsState();
