import { invoke, isTauri } from "@tauri-apps/api/core";
import { i18n } from "$lib/i18n/i18n.svelte";
import { themes } from "$lib/themes/themes.svelte";

type ExtensionFile = { name: string; contents: string };
type Extensions = { folder: string; themes: ExtensionFile[]; languages: ExtensionFile[] };

function parse(file: ExtensionFile): Record<string, unknown> | null {
  try {
    const data = JSON.parse(file.contents);
    return data && typeof data === "object" ? data : null;
  } catch {
    return null;
  }
}

/**
 * Registers the user's themes (themes/*.json) and translations (languages/<code>.json) from the
 * config folder. Broken files are skipped so one bad file can't stop cbit from starting.
 * Returns the config folder, or null outside the app.
 */
export async function loadUserExtensions(): Promise<string | null> {
  if (!isTauri()) return null;
  const extensions = await invoke<Extensions>("user_extensions");

  for (const file of extensions.themes) {
    const data = parse(file);
    if (data && typeof data.id === "string" && typeof data.name === "string") {
      themes.add(data as Parameters<typeof themes.add>[0]);
    } else {
      console.warn(`Skipping theme ${file.name}.json: it needs "id" and "name"`);
    }
  }

  for (const file of extensions.languages) {
    const data = parse(file);
    if (data && typeof data.name === "string" && data.strings && typeof data.strings === "object") {
      i18n.add(file.name, data.name, data.strings as Record<string, Record<string, string>>);
    } else {
      console.warn(`Skipping language ${file.name}.json: it needs "name" and "strings"`);
    }
  }

  return extensions.folder;
}
