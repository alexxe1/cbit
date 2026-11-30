import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { EditorView } from "@codemirror/view";
import { tags as t } from "@lezer/highlight";

// Colors come from CSS variables, so switching the app theme restyles the editor
// without reconfiguring CodeMirror.

const editorTheme = EditorView.theme({
  "&": {
    height: "100%",
    color: "var(--text)",
    backgroundColor: "transparent",
    fontSize: "var(--text-code)",
  },
  "&.cm-focused": {
    outline: "none",
  },
  ".cm-scroller": {
    fontFamily: "var(--font-mono)",
    fontVariantLigatures: "var(--code-ligatures)",
    fontFeatureSettings: "var(--code-features)",
    lineHeight: "1.65",
    paddingTop: "8px",
  },
  ".cm-content": {
    caretColor: "var(--cursor)",
    paddingLeft: "6px",
  },
  ".cm-cursor, .cm-dropCursor": {
    borderLeftColor: "var(--cursor)",
    borderLeftWidth: "2px",
  },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, ::selection":
    {
      backgroundColor: "var(--selection)",
    },
  ".cm-activeLine": {
    backgroundColor: "var(--active-line)",
  },
  // In the Notebook theme this border is the red margin line of a school notebook.
  ".cm-gutters": {
    backgroundColor: "transparent",
    color: "var(--line-number)",
    borderRight: "1px solid var(--margin)",
    paddingLeft: "8px",
  },
  ".cm-activeLineGutter": {
    backgroundColor: "transparent",
    color: "var(--text)",
  },
  ".cm-foldPlaceholder": {
    backgroundColor: "var(--hover)",
    color: "var(--text-muted)",
    border: "none",
  },
  "&.cm-focused .cm-matchingBracket": {
    backgroundColor: "var(--active)",
    outline: "1px solid var(--border)",
  },
  ".cm-searchMatch": {
    backgroundColor: "var(--selection)",
  },
  ".cm-tooltip, .cm-panels": {
    backgroundColor: "var(--bg)",
    color: "var(--text)",
    border: "1px solid var(--border)",
    borderRadius: "var(--radius-control)",
  },
  // clangd's documentation (hover and completion details).
  ".cm-lsp-hover, .cm-completionInfo": {
    maxWidth: "min(520px, 80vw)",
    padding: "6px 10px",
    fontFamily: "var(--font)",
    fontSize: "13px",
    lineHeight: "1.5",
  },
  ".cm-tooltip hr": {
    border: "none",
    borderTop: "1px solid var(--border)",
    margin: "6px 0",
  },
  ".cm-tooltip code, .cm-tooltip pre": {
    fontFamily: "var(--font-mono)",
  },
  ".cm-lsp-definition": {
    display: "block",
    width: "100%",
    marginTop: "6px",
    paddingTop: "6px",
    color: "var(--text-muted)",
    font: "inherit",
    textAlign: "left",
    background: "none",
    border: "none",
    borderTop: "1px solid var(--border)",
    cursor: "pointer",
  },
  ".cm-lsp-definition:hover": {
    color: "var(--text)",
  },
  ".cm-lsp-documentation ul": {
    margin: "2px 0",
    paddingLeft: "18px",
  },
  ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "var(--active)",
    color: "var(--text)",
  },
});

const highlightStyle = HighlightStyle.define([
  { tag: t.keyword, color: "var(--syntax-keyword)" },
  { tag: t.typeName, color: "var(--syntax-type)" },
  { tag: t.function(t.variableName), color: "var(--syntax-function)" },
  { tag: t.function(t.propertyName), color: "var(--syntax-function)" },
  { tag: t.string, color: "var(--syntax-string)" },
  { tag: [t.number, t.bool, t.null], color: "var(--syntax-number)" },
  { tag: t.comment, color: "var(--syntax-comment)", fontStyle: "italic" },
  { tag: [t.processingInstruction, t.special(t.name)], color: "var(--syntax-preprocessor)" },
  { tag: t.operator, color: "var(--syntax-operator)" },
]);

export const cbitEditorTheme = [editorTheme, syntaxHighlighting(highlightStyle)];
