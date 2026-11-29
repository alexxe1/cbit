import { indentLess, indentMore } from "@codemirror/commands";
import { getIndentUnit } from "@codemirror/language";
import { countColumn, EditorSelection } from "@codemirror/state";
import type { Command, KeyBinding } from "@codemirror/view";

/**
 * Same as VS Code: if a selection spans several lines, Tab indents those lines.
 * Otherwise it replaces the selection (if any) with spaces up to the next tab stop.
 */
const insertIndent: Command = (view) => {
  const { state } = view;
  const spansLines = state.selection.ranges.some(
    (range) => state.doc.lineAt(range.from).number !== state.doc.lineAt(range.to).number,
  );
  if (spansLines) {
    return indentMore(view);
  }

  const unit = getIndentUnit(state);
  view.dispatch(
    state.changeByRange((range) => {
      const line = state.doc.lineAt(range.from);
      const column = countColumn(line.text.slice(0, range.from - line.from), state.tabSize);
      const spaces = " ".repeat(unit - (column % unit));
      return {
        changes: { from: range.from, to: range.to, insert: spaces },
        range: EditorSelection.cursor(range.from + spaces.length),
      };
    }),
    { scrollIntoView: true, userEvent: "input" },
  );
  return true;
};

export const tabKeymap: KeyBinding[] = [{ key: "Tab", run: insertIndent, shift: indentLess }];
