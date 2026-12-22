import { EditorView, hoverTooltip } from "@codemirror/view";

/** Answers with an expression's value while the program is paused, else null (see debugger). */
let valueOf: ((expression: string) => Promise<string | null>) | null = null;
export function setDebugValueProvider(provider: (expression: string) => Promise<string | null>) {
  valueOf = provider;
}

/** A name, and the members reached from it: "p", "p.x", "lista->siguiente". */
const EXPRESSION = /[A-Za-z_]\w*(?:(?:\.|->)[A-Za-z_]\w*)*/g;

/** The expression under the pointer, up to the name the pointer is on. */
export function expressionAt(view: EditorView, pos: number): { from: number; to: number; text: string } | null {
  const line = view.state.doc.lineAt(pos);
  const word = view.state.wordAt(pos);
  if (!word) return null;
  for (const match of line.text.matchAll(EXPRESSION)) {
    const from = line.from + match.index;
    const to = from + match[0].length;
    if (from <= word.from && word.to <= to) {
      return { from, to: word.to, text: view.state.sliceDoc(from, word.to) };
    }
  }
  return null;
}

export const debugHoverExtension = [
  hoverTooltip(async (view, pos) => {
    if (!valueOf) return null;
    const expression = expressionAt(view, pos);
    if (!expression) return null;
    const value = await valueOf(expression.text);
    if (value === null) return null;
    return {
      pos: expression.from,
      end: expression.to,
      above: true,
      create: () => {
        const dom = document.createElement("div");
        dom.className = "cm-debug-value";
        dom.textContent = `${expression.text} = ${value}`;
        return { dom };
      },
    };
  }),
  EditorView.baseTheme({
    ".cm-debug-value": {
      padding: "3px 8px",
      fontFamily: "var(--font-mono)",
      whiteSpace: "pre-wrap",
      maxWidth: "60ch",
    },
  }),
];
