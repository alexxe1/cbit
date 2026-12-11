import type { Component } from "svelte";
import {
  BookOpenText,
  File,
  FileArchive,
  FileBox,
  FileCode,
  FileCog,
  FileDigit,
  FileImage,
  FileText,
  FileType,
} from "@lucide/svelte";

/**
 * What a file is, as far as the tree's icons go. The icon set maps each kind to a drawing and the
 * theme gives it its color (`.icon.<kind>`), so either can be swapped without the other.
 */
export type FileKind =
  | "c"
  | "cpp"
  | "header"
  | "codeblocks"
  | "markdown"
  | "text"
  | "pdf"
  | "binary"
  | "object"
  | "image"
  | "archive"
  | "other";

const KINDS: Record<string, FileKind> = {
  c: "c",
  cc: "cpp",
  cpp: "cpp",
  cxx: "cpp",
  "c++": "cpp",
  h: "header",
  hh: "header",
  hpp: "header",
  hxx: "header",
  cbp: "codeblocks",
  md: "markdown",
  txt: "text",
  pdf: "pdf",
  dat: "binary",
  bin: "binary",
  o: "object",
  obj: "object",
  a: "object",
  lib: "object",
  png: "image",
  jpg: "image",
  jpeg: "image",
  gif: "image",
  bmp: "image",
  svg: "image",
  zip: "archive",
  rar: "archive",
  "7z": "archive",
  gz: "archive",
  tar: "archive",
};

export function fileKind(name: string): FileKind {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? (KINDS[name.slice(dot + 1).toLowerCase()] ?? "other") : "other";
}

export const fileIcons: Record<FileKind, Component> = {
  c: FileCode,
  cpp: FileCode,
  header: FileType,
  codeblocks: FileCog,
  markdown: BookOpenText,
  text: FileText,
  pdf: FileText,
  binary: FileDigit,
  object: FileBox,
  image: FileImage,
  archive: FileArchive,
  other: File,
};
