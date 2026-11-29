// Every key becomes a CSS custom property:
//   ui["text-muted"]   -> --text-muted
//   syntax["keyword"]  -> --syntax-keyword
export const UI_KEYS = [
  "bg", // the "desk": toolbar, sidebar and status bar sit directly on it
  "surface", // the "sheet": editor and bottom panel
  "hover",
  "active",
  "border",
  "text",
  "text-muted",
  "run", // the one filled button in the app
  "on-run",
  "focus",
  // Build results: diagnostics, build log and status
  "error",
  "warning",
  "info",
  "success",
  "yellow",
  "green",
  "blue",
  "red",
  "purple",
  "cursor",
  "selection",
  "active-line",
  "line-number",
  "margin", // line between the gutter and the code
] as const;

export const SYNTAX_KEYS = [
  "keyword",
  "type",
  "function",
  "string",
  "number",
  "comment",
  "preprocessor",
  "operator",
] as const;

export type UiKey = (typeof UI_KEYS)[number];
export type SyntaxKey = (typeof SYNTAX_KEYS)[number];

export type Theme = {
  id: string;
  name: string;
  kind: "dark" | "light";
  ui: Record<UiKey, string>;
  syntax: Record<SyntaxKey, string>;
};

/** Shape of a user-provided theme file. Any color may be missing. */
export type ThemeFile = {
  id: string;
  name: string;
  kind?: string;
  ui?: Partial<Record<string, string>>;
  syntax?: Partial<Record<string, string>>;
};
