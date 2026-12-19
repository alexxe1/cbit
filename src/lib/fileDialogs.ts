import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { examErrorText } from "$lib/exam/errors";

export type FileFilter = { name: string; extensions: string[] };

type PickOptions = {
  kind: "open" | "folder" | "save";
  multiple?: boolean;
  defaultPath?: string;
  filters?: FileFilter[];
  title?: string;
  acceptLabel?: string;
};

/**
 * Instead of the dialog plugin, so the dialog stays in front of cbit (see dialogs.rs). During an
 * exam no dialog opens at all: it would let the student browse the whole disk.
 */
async function pick(options: PickOptions): Promise<string[]> {
  try {
    return await invoke<string[]>("pick_paths", { options });
  } catch (error) {
    await message(examErrorText(error), { kind: "warning" });
    return [];
  }
}

export async function pickFiles(options: { multiple?: boolean; filters?: FileFilter[] }): Promise<string[]> {
  return pick({ kind: "open", ...options });
}

export async function pickFolder(
  defaultPath?: string,
  labels: { title?: string; acceptLabel?: string } = {},
): Promise<string | null> {
  return (await pick({ kind: "folder", defaultPath, ...labels }))[0] ?? null;
}

export async function pickSavePath(defaultPath: string, filters: FileFilter[]): Promise<string | null> {
  return (await pick({ kind: "save", defaultPath, filters }))[0] ?? null;
}
