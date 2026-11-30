import { basicSetup } from "codemirror";
import { keymap } from "@codemirror/view";
import { EditorState, type Extension } from "@codemirror/state";
import { indentUnit } from "@codemirror/language";
import { cpp } from "@codemirror/lang-cpp";
import { cbitEditorTheme } from "./theme";
import { tabKeymap } from "./indent";
import { diagnosticsExtension } from "./diagnostics";

const C_LIKE = /\.(c|h|cc|cpp|cxx|hh|hpp|hxx)$/i;

/** `languageServer` is clangd's extension for this file (empty when clangd isn't running). */
export function createExtensions(fileName: string, listener: Extension, languageServer: Extension = []): Extension[] {
  return [
    basicSetup,
    keymap.of(tabKeymap),
    C_LIKE.test(fileName) ? cpp() : [],
    EditorState.tabSize.of(4),
    indentUnit.of("    "),
    cbitEditorTheme,
    diagnosticsExtension,
    languageServer,
    listener,
  ];
}
