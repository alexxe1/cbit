import { en, type Translation } from "./en";
import { es } from "./es";

export type Language = {
  code: string;
  name: string; // in its own language: "English", "Español"...
  strings: Translation;
};

type TranslationFile = Record<string, Record<string, string>>;

/** format("Ln {line}", { line: 3 }) -> "Ln 3" */
export function format(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (match, key) => (key in values ? String(values[key]) : match));
}

/** Falls back to English for any string missing from a user-provided translation. */
function completeTranslation(file: TranslationFile): Translation {
  const result = structuredClone(en);
  for (const section of Object.keys(en) as (keyof Translation)[]) {
    const strings = result[section] as Record<string, string>;
    for (const key of Object.keys(strings)) {
      const translated = file[section]?.[key];
      if (typeof translated === "string") strings[key] = translated;
    }
  }
  return result;
}

class I18n {
  languages = $state.raw<Language[]>([
    { code: "en", name: "English", strings: en },
    { code: "es", name: "Español", strings: es },
  ]);
  code = $state("en");

  t: Translation = $derived(this.languages.find((l) => l.code === this.code)?.strings ?? en);

  setLanguage(code: string) {
    if (!this.languages.some((l) => l.code === code)) return;
    this.code = code;
    document.documentElement.lang = code;
  }

  add(code: string, name: string, file: TranslationFile) {
    const language = { code, name, strings: completeTranslation(file) };
    this.languages = [...this.languages.filter((l) => l.code !== code), language];
  }
}

export const i18n = new I18n();
