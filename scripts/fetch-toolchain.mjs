// Downloads the compiler and clangd that the Windows installer bundles, checks their SHA-256
// and unpacks them into src-tauri/toolchain/, which tauri.windows.conf.json ships as resources.
//
//   node scripts/fetch-toolchain.mjs x64    (or x86, for 32-bit Windows)
//
// Downloads are kept in src-tauri/toolchain-cache/. Needs 7-Zip (7z) to unpack.

import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const W64DEVKIT = "2.11.0";
const CLANGD = "23.1.0";

const DOWNLOADS = {
  x64: [
    {
      name: "w64devkit",
      url: `https://github.com/skeeto/w64devkit/releases/download/v${W64DEVKIT}/w64devkit-x64-${W64DEVKIT}.7z.exe`,
      sha256: "54c2bb9962e8a30c8270e34c5efc3d5fee579f53087fa7d435b95fbba2af7b2b",
      folder: "w64devkit",
    },
    {
      name: "clangd",
      url: `https://github.com/clangd/clangd/releases/download/${CLANGD}/clangd-windows-${CLANGD}.zip`,
      sha256: "23412a240756a162e7b98a282f36aa2a23a88db5ce16a0cbc4fef7253768c810",
      folder: `clangd_${CLANGD}`,
    },
  ],
  // clangd has no official 32-bit build; cbit works without it (no completion or live errors).
  x86: [
    {
      name: "w64devkit",
      url: `https://github.com/skeeto/w64devkit/releases/download/v${W64DEVKIT}/w64devkit-x86-${W64DEVKIT}.7z.exe`,
      sha256: "f7e8c79eacc4cbdd718a4cbb6519f2f370311017dc08f7750abedb4340d1b65d",
      folder: "w64devkit",
    },
  ],
};

const arch = process.argv[2];
if (!DOWNLOADS[arch]) {
  console.error("usage: node scripts/fetch-toolchain.mjs <x64|x86>");
  process.exit(2);
}

const root = new URL("../src-tauri/", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
const cache = join(root, "toolchain-cache");
const target = join(root, "toolchain");

function sha256(file) {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}

async function download(item) {
  const file = join(cache, item.url.split("/").pop());
  if (existsSync(file) && sha256(file) === item.sha256) return file;
  console.log(`Downloading ${item.url}`);
  const response = await fetch(item.url);
  if (!response.ok) throw new Error(`${item.url}: HTTP ${response.status}`);
  writeFileSync(file, Buffer.from(await response.arrayBuffer()));
  const actual = sha256(file);
  if (actual !== item.sha256) {
    rmSync(file);
    throw new Error(`${file}: expected SHA-256 ${item.sha256}, got ${actual}`);
  }
  return file;
}

function sevenZip() {
  const candidates = ["7z", "7za", "C:\\Program Files\\7-Zip\\7z.exe"];
  for (const program of candidates) {
    try {
      execFileSync(program, ["i"], { stdio: "ignore" });
      return program;
    } catch {}
  }
  throw new Error("7-Zip (7z) is needed to unpack the toolchain.");
}

mkdirSync(cache, { recursive: true });
rmSync(target, { recursive: true, force: true });
mkdirSync(target, { recursive: true });
const unpacker = sevenZip();

for (const item of DOWNLOADS[arch]) {
  const archive = await download(item);
  // The w64devkit .7z.exe is a self-extracting 7z archive; 7-Zip opens it like any other.
  execFileSync(unpacker, ["x", archive, `-o${target}`, "-y"], { stdio: "ignore" });
  if (item.folder !== item.name) renameSync(join(target, item.folder), join(target, item.name));
  console.log(`Unpacked ${item.name} into ${join(target, item.name)}`);
}
