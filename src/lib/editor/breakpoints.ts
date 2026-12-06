import { Decoration, EditorView, GutterMarker, ViewPlugin, gutter } from "@codemirror/view";
import { RangeSet, StateEffect, StateField, type EditorState, type Extension } from "@codemirror/state";

/** The position is anywhere in the line. */
const toggleBreakpoint = StateEffect.define<number>({ map: (pos, changes) => changes.mapPos(pos) });

/** Where the program is paused (1-based line), or null. */
export const setDebugLine = StateEffect.define<number | null>();

class BreakpointMarker extends GutterMarker {
  toDOM() {
    const dot = document.createElement("span");
    dot.className = "cm-breakpoint";
    return dot;
  }
}

class PausedMarker extends GutterMarker {
  toDOM() {
    const arrow = document.createElement("span");
    arrow.className = "cm-debug-arrow";
    return arrow;
  }
}

const breakpointMarker = new BreakpointMarker();
const pausedMarker = new PausedMarker();

/** One marker per line, at the line's start, so markers follow their line as text changes. */
function atLineStarts(state: EditorState, positions: number[]): RangeSet<GutterMarker> {
  const starts = [...new Set(positions.map((pos) => state.doc.lineAt(Math.min(pos, state.doc.length)).from))];
  return RangeSet.of(starts.sort((a, b) => a - b).map((from) => breakpointMarker.range(from)));
}

function positionsOf(set: RangeSet<GutterMarker>): number[] {
  const positions: number[] = [];
  for (let cursor = set.iter(); cursor.value; cursor.next()) positions.push(cursor.from);
  return positions;
}

const breakpointField = StateField.define<RangeSet<GutterMarker>>({
  create: () => RangeSet.empty,
  update(set, tr) {
    let positions = positionsOf(set.map(tr.changes));
    for (const effect of tr.effects) {
      if (!effect.is(toggleBreakpoint)) continue;
      const line = tr.state.doc.lineAt(effect.value);
      const without = positions.filter((pos) => tr.state.doc.lineAt(pos).number !== line.number);
      positions = without.length < positions.length ? without : [...positions, line.from];
    }
    // Joining two lines can leave two markers on one: atLineStarts keeps one.
    return tr.docChanged || tr.effects.length ? atLineStarts(tr.state, positions) : set;
  },
});

/** The paused line's start, kept as a position so it follows the code if the user edits. */
const debugLineField = StateField.define<number | null>({
  create: () => null,
  update(pos, tr) {
    if (pos !== null) pos = tr.changes.mapPos(pos);
    for (const effect of tr.effects) {
      if (!effect.is(setDebugLine)) continue;
      const line = effect.value;
      pos = line === null || line > tr.state.doc.lines ? null : tr.state.doc.line(line).from;
    }
    return pos === null ? null : tr.state.doc.lineAt(pos).from;
  },
  provide: (field) =>
    EditorView.decorations.from(field, (pos) =>
      pos === null ? Decoration.none : Decoration.set(Decoration.line({ class: "cm-debug-line" }).range(pos)),
    ),
});

/** The breakpoints' lines, 1-based. */
export function breakpointLines(state: EditorState): number[] {
  const set = state.field(breakpointField, false);
  return set ? positionsOf(set).map((pos) => state.doc.lineAt(pos).number) : [];
}

export function toggleBreakpointAt(view: EditorView, pos: number) {
  view.dispatch({ effects: toggleBreakpoint.of(pos) });
}

/** Called after the user adds or removes a breakpoint in the editor. */
let onToggle: ((state: EditorState) => void) | null = null;
export function onBreakpointToggle(callback: (state: EditorState) => void) {
  onToggle = callback;
}

/** Clicking a line number toggles too: the dot's column is narrow. Gutters are outside the
 * content, where EditorView.domEventHandlers listens, so this listens on the whole editor. */
const lineNumberClicks = ViewPlugin.fromClass(
  class {
    constructor(private view: EditorView) {
      view.dom.addEventListener("mousedown", this.onMouseDown);
    }
    onMouseDown = (event: MouseEvent) => {
      if (event.button !== 0 || !(event.target instanceof Element) || !event.target.closest(".cm-lineNumbers")) return;
      const line = this.view.lineBlockAtHeight(event.clientY - this.view.documentTop);
      toggleBreakpointAt(this.view, line.from);
      event.preventDefault();
    };
    destroy() {
      this.view.dom.removeEventListener("mousedown", this.onMouseDown);
    }
  },
);

export const breakpointsExtension: Extension = [
  breakpointField,
  debugLineField,
  gutter({
    class: "cm-breakpoint-gutter",
    markers: (view) => {
      const pos = view.state.field(debugLineField);
      const paused = pos === null ? RangeSet.empty : RangeSet.of(pausedMarker.range(pos));
      return [view.state.field(breakpointField), paused];
    },
    initialSpacer: () => breakpointMarker,
    renderEmptyElements: true, // for the hover hint on lines without a breakpoint
    domEventHandlers: {
      mousedown(view, line) {
        toggleBreakpointAt(view, line.from);
        return true;
      },
    },
  }),
  lineNumberClicks,
  EditorView.updateListener.of((update) => {
    const toggled = update.transactions.some((tr) => tr.effects.some((e) => e.is(toggleBreakpoint)));
    if (toggled) onToggle?.(update.state);
  }),
  EditorView.baseTheme({
    ".cm-breakpoint-gutter .cm-gutterElement": {
      width: "14px",
      position: "relative",
      cursor: "pointer",
    },
    ".cm-lineNumbers .cm-gutterElement": { cursor: "pointer" },
    ".cm-breakpoint, .cm-breakpoint-gutter .cm-gutterElement:hover::before": {
      position: "absolute",
      left: "2px",
      top: "50%",
      width: "10px",
      height: "10px",
      marginTop: "-5px",
      borderRadius: "50%",
      backgroundColor: "var(--red)",
    },
    ".cm-breakpoint-gutter .cm-gutterElement:hover::before": {
      content: '""',
      opacity: "0.35",
    },
    ".cm-debug-arrow": {
      position: "absolute",
      left: "3px",
      top: "50%",
      marginTop: "-6px",
      width: "0",
      height: "0",
      borderTop: "6px solid transparent",
      borderBottom: "6px solid transparent",
      borderLeft: "9px solid var(--yellow)",
    },
    ".cm-debug-line": {
      backgroundColor: "color-mix(in srgb, var(--yellow) 15%, transparent)",
    },
  }),
];
