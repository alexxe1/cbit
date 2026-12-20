import { invoke } from "@tauri-apps/api/core";

export async function readBytes(path: string): Promise<Uint8Array> {
  return new Uint8Array(await invoke<ArrayBuffer>("read_binary_file", { path }));
}

const MIME: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  bmp: "image/bmp",
  svg: "image/svg+xml",
};

/** A blob: URL for an image on disk; the webview can't load file paths itself. */
export async function imageUrl(path: string): Promise<string> {
  const extension = path.split(".").pop()?.toLowerCase() ?? "";
  const bytes = await readBytes(path);
  return URL.createObjectURL(new Blob([bytes as BlobPart], { type: MIME[extension] ?? "application/octet-stream" }));
}

export function dirOf(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")));
}

/** "img/a.png" next to "/tp/consigna.md" -> "/tp/img/a.png", with ".." resolved. */
export function resolvePath(dir: string, relative: string): string {
  const separator = dir.includes("\\") && !dir.includes("/") ? "\\" : "/";
  const parts = dir.split(/[\\/]/);
  for (const part of decodeURIComponent(relative).split(/[\\/]/)) {
    if (part === "..") parts.pop();
    else if (part && part !== ".") parts.push(part);
  }
  return parts.join(separator);
}
