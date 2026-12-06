import { basicSetup } from "codemirror";
import { keymap } from "@codemirror/view";
import { Compartment, EditorState, type Extension } from "@codemirror/state";
import { indentUnit } from "@codemirror/language";
import { cpp } from "@codemirror/lang-cpp";
import { cbitEditorTheme } from "./theme";
import { tabKeymap } from "./indent";
import { diagnosticsExtension } from "./diagnostics";
import { breakpointsExtension } from "./breakpoints";
import { debugHoverExtension } from "./debugHover";

const C_LIKE = /\.(c|h|cc|cpp|cxx|c\+\+|hh|hpp|hxx)$/i;

/** Holds clangd's extension, so a restarted clangd can replace it in files already open. */
export const languageServerSlot = new Compartment();

/** `languageServer` is clangd's extension for this file (empty when clangd isn't running). */
export function createExtensions(fileName: string, listener: Extension, languageServer: Extension = []): Extension[] {
  return [
    breakpointsExtension, // first, so its gutter sits left of the line numbers
    basicSetup,
    keymap.of(tabKeymap),
    C_LIKE.test(fileName) ? cpp() : [],
    EditorState.tabSize.of(4),
    indentUnit.of("    "),
    cbitEditorTheme,
    diagnosticsExtension,
    debugHoverExtension,
    languageServerSlot.of(languageServer),
    listener,
  ];
}
