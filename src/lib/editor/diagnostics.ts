import { StateEffect, StateField, type EditorState, type Range } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";

export type Severity = "error" | "warning" | "note";

/** Mirrors `Diagnostic` in src-tauri/src/diagnostics.rs. */
export type Diagnostic = {
  file: string;
  line: number; // 1-based, 0 when there's no location (linker errors)
  column: number;
  severity: Severity;
  message: string;
  outputLine: number; // index of the line in the compiler output
};

/** Replaces the diagnostics shown in an editor. */
export const setDiagnostics = StateEffect.define<Diagnostic[]>();

/** The message shown after the end of the line, Error Lens style. */
class MessageWidget extends WidgetType {
  constructor(
    readonly text: string,
    readonly severity: Severity,
  ) {
    super();
  }

  eq(other: MessageWidget) {
    return other.text === this.text && other.severity === this.severity;
  }

  toDOM() {
    const span = document.createElement("span");
    span.className = `cm-diag-message cm-diag-${this.severity}`;
    span.textContent = this.text;
    return span;
  }
}

function decorate(state: EditorState, diagnostics: Diagnostic[]): DecorationSet {
  const byLine = new Map<number, Diagnostic[]>();
  for (const d of diagnostics) {
    if (d.severity === "note" || d.line < 1 || d.line > state.doc.lines) continue;
    byLine.set(d.line, [...(byLine.get(d.line) ?? []), d]);
  }

  const ranges: Range<Decoration>[] = [];
  for (const [lineNumber, list] of byLine) {
    const line = state.doc.line(lineNumber);
    const shown = list.find((d) => d.severity === "error") ?? list[0];

    ranges.push(Decoration.line({ class: `cm-diag-line-${shown.severity}` }).range(line.from));

    for (const d of list) {
      const pos = Math.min(line.from + Math.max(d.column - 1, 0), line.to);
      const word = state.wordAt(pos);
      const from = word?.from ?? pos;
      const to = word?.to ?? Math.min(pos + 1, line.to);
      if (to > from) {
        ranges.push(Decoration.mark({ class: `cm-diag-underline-${d.severity}` }).range(from, to));
      }
    }

    const more = list.length > 1 ? `  (+${list.length - 1})` : "";
    const widget = new MessageWidget(shown.message + more, shown.severity);
    ranges.push(Decoration.widget({ widget, side: 1 }).range(line.to));
  }
  return Decoration.set(ranges, true);
}

const diagnosticsField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decorations, tr) {
    if (tr.docChanged) {
      // A message about a line the user just changed or deleted no longer applies.
      const old = tr.startState.doc;
      const touched: [number, number][] = [];
      tr.changes.iterChangedRanges((fromA, toA) => {
        let first = old.lineAt(fromA);
        // Deleting whole lines starts at the end of the line above, which stays intact.
        if (fromA < toA && fromA === first.to) first = old.lineAt(fromA + 1);
        touched.push([first.from, old.lineAt(toA).to]);
      });
      decorations = decorations.update({
        filter: (from, to) => !touched.some(([start, end]) => from <= end && to >= start),
      });
    }
    // The rest follow their code until the next build.
    decorations = decorations.map(tr.changes);
    for (const effect of tr.effects) {
      if (effect.is(setDiagnostics)) decorations = decorate(tr.state, effect.value);
    }
    return decorations;
  },
  provide: (field) => EditorView.decorations.from(field),
});

const diagnosticsTheme = EditorView.baseTheme({
  ".cm-diag-line-error": {
    backgroundColor: "color-mix(in srgb, var(--error) 9%, transparent)",
  },
  ".cm-diag-line-warning": {
    backgroundColor: "color-mix(in srgb, var(--warning) 8%, transparent)",
  },
  ".cm-diag-underline-error": {
    textDecoration: "underline wavy var(--error)",
    textDecorationSkipInk: "none",
    textUnderlineOffset: "3px",
  },
  ".cm-diag-underline-warning": {
    textDecoration: "underline wavy var(--warning)",
    textDecorationSkipInk: "none",
    textUnderlineOffset: "3px",
  },
  ".cm-diag-message": {
    marginLeft: "2.5em",
    fontFamily: "var(--font)",
    fontSize: "0.85em",
  },
  ".cm-diag-error": { color: "var(--error)" },
  ".cm-diag-warning": { color: "var(--warning)" },
});

export const diagnosticsExtension = [diagnosticsField, diagnosticsTheme];
