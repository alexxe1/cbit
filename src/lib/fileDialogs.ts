import { invoke } from "@tauri-apps/api/core";

export type FileFilter = { name: string; extensions: string[] };

type PickOptions = {
  kind: "open" | "folder" | "save";
  multiple?: boolean;
  defaultPath?: string;
  filters?: FileFilter[];
  title?: string;
  acceptLabel?: string;
};

/** Instead of the dialog plugin, so the dialog stays in front of cbit (see dialogs.rs). */
function pick(options: PickOptions): Promise<string[]> {
  return invoke<string[]>("pick_paths", { options });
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
