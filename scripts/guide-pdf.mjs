// Builds the teacher guide PDF with Chromium: node scripts/guide-pdf.mjs <repo> <out.pdf>
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
const [repo, out] = process.argv.slice(2);
const require = createRequire(repo + "/package.json");
const MarkdownIt = require("markdown-it");
const md = new MarkdownIt({ html: false, linkify: true, typographer: false });
// Heading ids as GitHub makes them, so the index links work in the PDF too.
const slug = (text) => text.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, "").trim().replace(/\s/g, "-");
md.core.ruler.push("ids", (state) => {
  state.tokens.forEach((token, i) => {
    if (token.type === "heading_open") token.attrSet("id", slug(state.tokens[i + 1].content));
  });
});
const src = readFileSync(`${repo}/docs/exam-mode.es.md`, "utf8").replace(/(!?)\[([^\]]*)\]\((?!https?:|#)([^)]+)\)/g, (m, image, text, p) =>
  // Pictures go into the PDF; links to other files point to GitHub, since the PDF is shared alone.
  image ? `![${text}](${repo}/docs/${p})` : `[${text}](https://github.com/alexxe1/cbit/blob/master/docs/${p})`);
const font = (pkg, file) => `${repo}/node_modules/@fontsource/${pkg}/files/${file}`;
const html = `<!doctype html><html lang="es"><meta charset="utf-8"><title>cbit: modo examen, guía para docentes</title>
<style>
@font-face{font-family:A;src:url(${font("atkinson-hyperlegible-next","atkinson-hyperlegible-next-latin-400-normal.woff2")})}
@font-face{font-family:A;font-weight:700;src:url(${font("atkinson-hyperlegible-next","atkinson-hyperlegible-next-latin-700-normal.woff2")})}
@font-face{font-family:M;src:url(${font("atkinson-hyperlegible-mono","atkinson-hyperlegible-mono-latin-400-normal.woff2")})}
@page{size:A4;margin:18mm 18mm 20mm}
body{font:10.5pt/1.5 A,sans-serif;color:#1c2421}
h1{font-size:20pt;margin:0 0 6pt;color:#1d3a30}
h2{font-size:14pt;margin:18pt 0 4pt;color:#1d3a30;break-after:avoid}
h3{font-size:11.5pt;margin:12pt 0 3pt;break-after:avoid}
code,pre{font-family:M,monospace;font-size:9.5pt}
code{background:#eef1ec;padding:0 3px;border-radius:3px}
pre{background:#eef1ec;padding:8pt 10pt;border-radius:6px;break-inside:avoid;white-space:pre-wrap}
pre code{background:none;padding:0}
blockquote{margin:8pt 0;padding:6pt 12pt;border-left:3px solid #c9a227;background:#faf6e6}
blockquote p{margin:0}
table{border-collapse:collapse;width:100%;font-size:9.5pt;break-inside:avoid}
th,td{border:1px solid #cfd6cf;padding:4pt 6pt;text-align:left;vertical-align:top}
th{background:#eef1ec}
img[alt="cbit"]{width:22mm;border:none;margin:0 0 4pt}
img{display:block;max-width:100%;max-height:105mm;margin:8pt auto;border:1px solid #cfd6cf;border-radius:6px;break-inside:avoid}
figure{margin:6pt 0;break-inside:avoid} figcaption{font-size:9pt;color:#5b6660}
a{color:#1f5f8b}
li{margin:2pt 0}h2#preguntas-frecuentes{break-before:page}h3{color:#1d3a30}

.alert{border:1px solid;border-left-width:4px;border-radius:6px;padding:6pt 10pt;margin:9pt 0;background:none;break-inside:avoid}
.alert p{margin:2pt 0}
.alert-title{font-weight:700;display:flex;align-items:center;gap:6pt}
.icon{display:inline-flex;align-items:center;justify-content:center;width:13pt;height:13pt;border-radius:50%;color:#fff;font-size:8.5pt}
.alert.important{border-color:#d9a63a;background:#fbf4e2}.important .alert-title{color:#7a4f00}.important .icon{background:#c98d14}
.alert.tip{border-color:#9cc3a3;background:#eef6ef}.tip .alert-title{color:#2d6a3a}.tip .icon{background:#3f8a4e}
.alert.note{border-color:#8fb4d1;background:#edf4fa}.note .alert-title{color:#1f5f8b}.note .icon{background:#3c7bab}
li.task{list-style:none;position:relative;margin:5pt 0}
li.task::before{content:"";position:absolute;left:-17pt;top:2pt;width:10pt;height:10pt;border:1.2px solid #1d3a30;border-radius:2px}
ol.quick{list-style:none;padding:0;counter-reset:q;display:grid;gap:8pt;margin:10pt 0 14pt}
ol.quick li{counter-increment:q;position:relative;padding:8pt 10pt 8pt 36pt;border:1px solid #cfd6cf;border-radius:8px;margin:0}
ol.quick li::before{content:counter(q);position:absolute;left:10pt;top:8pt;width:18pt;height:18pt;border-radius:50%;background:#1d3a30;color:#fff;font-weight:700;text-align:center;line-height:18pt;font-size:10pt}
h2[id="anexo-técnico"],h2[id="9-preguntas-frecuentes"],h2[id="7-corregir-las-entregas"]{break-before:page}
h2#guía-rápida{font-size:15pt}
</style><body>${md.render(src)}
</body></html>`;
const alerts = { NOTE: ["note", "Nota", "ℹ"], TIP: ["tip", "Consejo", "✓"], IMPORTANT: ["important", "Importante", "!"], WARNING: ["important", "Atención", "!"] };
const finished = html
  // GitHub's alert boxes: > [!IMPORTANT]
  .replace(/<blockquote>\s*<p>\[!(NOTE|TIP|IMPORTANT|WARNING)\]\s*/g, (m, kind) => {
    const [cls, label, icon] = alerts[kind];
    return `<blockquote class="alert ${cls}"><p class="alert-title"><span class="icon">${icon}</span>${label}</p><p>`;
  })
  // Task lists: - [ ]
  .replace(/<li>\[ \] /g, '<li class="task">')
  .replace(/(<h2 id="guía-rápida">[\s\S]*?)<ol>/, '$1<ol class="quick">');
const work = mkdtempSync(`${tmpdir()}/cbit-guide-`);
writeFileSync(`${work}/guide.html`, finished);
// Mermaid draws after load; print the drawn page, without its scripts.
const flags = ["--headless", "--no-sandbox", "--allow-file-access-from-files", "--virtual-time-budget=10000"];
const dom = execFileSync("chromium", [...flags, "--dump-dom", `file://${work}/guide.html`], { stdio: ["ignore", "pipe", "ignore"] }).toString();
writeFileSync(`${work}/drawn.html`, "<!doctype html>" + dom.replace(/<script[\s\S]*?<\/script>/g, ""));
execFileSync("chromium", [...flags, "--no-pdf-header-footer", `--print-to-pdf=${out}`, `file://${work}/drawn.html`], { stdio: "ignore" });
