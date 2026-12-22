import { LSPPlugin, jumpToDefinition } from "@codemirror/lsp-client";
import { closeHoverTooltips, hoverTooltip, type EditorView } from "@codemirror/view";
import { i18n } from "$lib/i18n/i18n.svelte";

type Labels = typeof i18n.t.hover;

/** "@param x the value", "\return the sum", "@param[in] p ..." */
const COMMAND = /^[@\\](\w+)(?:\[[^\]]*\])?\s*(.*)$/;
const RETURNS = /^(return|returns|result|retval)$/;

/** clangd 18 shows Doxygen comments as plain text; this folds the common commands into the tooltip. */
export function formatDoxygen(markdown: string, labels: Labels): string {
  const lines = markdown.split("\n");
  const params = new Map<string, string>();
  let returns = "";
  for (const line of lines) {
    const command = COMMAND.exec(line.trim());
    if (!command) continue;
    const [, tag, text] = command;
    if (tag === "param") {
      const [name, ...description] = text.split(/\s+/);
      params.set(name, description.join(" "));
    } else if (RETURNS.test(tag)) {
      returns = text;
    }
  }

  const kinds: Record<string, string> = {
    function: labels.function,
    variable: labels.variable,
    param: labels.parameter,
    field: labels.field,
    macro: labels.macro,
    struct: labels.struct,
    "type-alias": labels.typeAlias,
    "string-literal": labels.stringLiteral,
    expression: labels.expression,
  };

  const out: string[] = [];
  for (const raw of lines) {
    const line = raw.trimEnd();
    const breakAfter = raw.slice(line.length); // Markdown hard breaks ("  ") must survive
    const command = COMMAND.exec(line.trim());
    if (command) {
      const [, tag, text] = command;
      if (tag === "param" || RETURNS.test(tag)) continue; // shown next to the parameter / type
      const label = tag === "note" ? labels.note : tag === "warning" ? labels.warning : null;
      out.push((tag === "brief" || tag === "details" ? text : `**${label ?? tag}:** ${text}`) + breakAfter);
      continue;
    }

    // Some have no name, and clangd quotes the kind instead: "### `string-literal`".
    const title = /^### `?([^\s`]+)`?(?: `(.+)`)?$/.exec(line);
    const returnType = /^→ `(.+)`$/.exec(line);
    const param = /^- `(.+)`$/.exec(line);
    const provided = /^provided by (`.+`)$/.exec(line);
    const type = /^Type: (`.+`)$/.exec(line);
    const size = /^Size: (.+)$/.exec(line);
    const value = /^Value = (.+)$/.exec(line);
    const scope = /^\/\/ In (.+)$/.exec(line);
    if (title) {
      const name = title[2] === undefined ? "" : ` \`${title[2]}\``;
      out.push(`### ${kinds[title[1]] ?? title[1]}${name}` + breakAfter);
    } else if (provided) {
      out.push(`${labels.providedBy} ${provided[1]}` + breakAfter);
    } else if (type) {
      out.push(`${labels.type}: ${type[1]}` + breakAfter);
    } else if (size) {
      out.push(`${labels.size}: ${size[1]}` + breakAfter);
    } else if (value) {
      out.push(`${labels.value} = ${value[1]}` + breakAfter);
    } else if (scope) {
      out.push(`// ${labels.inScope} ${scope[1]}` + breakAfter);
    } else if (line === "Parameters:") {
      out.push(`**${labels.parameters}**` + breakAfter);
    } else if (returnType) {
      out.push(`**${labels.returns}** \`${returnType[1]}\`${returns ? ` — ${returns}` : ""}` + breakAfter);
    } else if (param) {
      const name = param[1].split(/[\s*&]+/).pop()!.replace(/\[.*$/, "");
      const description = params.get(name);
      out.push(description ? `${line} — ${description}${breakAfter}` : raw);
    } else {
      out.push(raw);
    }
  }
  return out.join("\n");
}

type HoverContents = string | { kind?: string; value: string } | (string | { value: string })[];

function toMarkdown(contents: HoverContents): string {
  if (typeof contents === "string") return contents;
  if (Array.isArray(contents)) return contents.map((part) => (typeof part === "string" ? part : part.value)).join("\n\n");
  return contents.value;
}

function goToDefinition(view: EditorView, pos: number) {
  view.dispatch({ selection: { anchor: pos }, effects: closeHoverTooltips });
  jumpToDefinition(view);
}

/** clangd's hover documentation, with Doxygen folded in and a button to jump to the definition. */
export const hoverDocumentation = hoverTooltip(
  async (view, pos) => {
    const plugin = LSPPlugin.get(view);
    if (!plugin || !plugin.client.serverCapabilities?.hoverProvider) return null;
    plugin.client.sync();

    let result: { contents: HoverContents } | null;
    try {
      result = await plugin.client.request("textDocument/hover", {
        textDocument: { uri: plugin.uri },
        position: plugin.toPosition(pos),
      });
    } catch {
      return null;
    }
    const markdown = result ? toMarkdown(result.contents) : "";
    if (!markdown.trim()) return null;

    return {
      pos,
      create() {
        const labels = i18n.t.hover;
        const dom = document.createElement("div");
        dom.className = "cm-lsp-hover";

        const documentation = document.createElement("div");
        documentation.className = "cm-lsp-documentation";
        documentation.innerHTML = plugin.docToHTML({ kind: "markdown", value: formatDoxygen(markdown, labels) });

        const button = document.createElement("button");
        button.className = "cm-lsp-definition";
        button.textContent = `${labels.goToDefinition}  F12`;
        button.addEventListener("click", () => goToDefinition(view, pos));

        dom.append(documentation, button);
        return { dom };
      },
    };
  },
  { hoverTime: 350 },
);
