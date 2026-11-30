<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { build } from "$lib/build/build.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";

  // "main.c:7:27: error: expected ';' before 'return'"
  const HEADER = /^(.*?:\d+(?::\d+)?): (fatal error|error|warning|note): (.*)$/;
  // "    7 |     printf(...)" or "      |     ^" — the code excerpt gcc quotes.
  const EXCERPT = /^\s*\d*\s*\|/;

  type Line =
    | { kind: "header"; location: string; severity: string; message: string }
    | { kind: "excerpt" | "context" | "error" | "plain"; text: string };

  function classify(text: string): Line {
    const match = HEADER.exec(text);
    if (match) {
      const severity = match[2] === "fatal error" ? "error" : match[2];
      return { kind: "header", location: match[1], severity, message: match[3] };
    }
    if (EXCERPT.test(text)) return { kind: "excerpt", text };
    if (/: (In function|In file included from)|^\s+from /.test(text)) return { kind: "context", text };
    if (/undefined reference|: error: /.test(text)) return { kind: "error", text };
    return { kind: "plain", text };
  }

  const lines = $derived(build.output ? build.output.split("\n").map(classify) : []);

  function diagnosticAt(index: number) {
    return build.diagnostics.find((d) => d.outputLine === index && d.line > 0);
  }
</script>

{#if !build.summary}
  <p class="empty">{i18n.t.panel.noBuildLog}</p>
{:else}
  <div class="log">
    {#if build.command}
      <div class="commands">
        {#each build.command.split("\n") as command}<div>$ {command}</div>{/each}
      </div>
    {/if}

    {#each lines as line, index}
      {@const diagnostic = diagnosticAt(index)}
      {#if line.kind === "header"}
        <button
          class="line header"
          disabled={!diagnostic}
          onclick={() => diagnostic && workspace.goTo(diagnostic.file, diagnostic.line, diagnostic.column)}
        >
          <span class="location">{line.location}:</span>
          <span class="severity {line.severity}">{line.severity}:</span>
          {line.message}
        </button>
      {:else}
        <div class="line {line.kind}">{line.text}</div>
      {/if}
    {/each}

    <div class="summary {build.summary.kind}">{build.summary.text}</div>
  </div>
{/if}

<style>
  .empty {
    margin: 0;
    color: var(--text-muted);
  }

  .log {
    font-family: var(--font-mono);
    font-size: 13px;
    line-height: 1.55;
    user-select: text;
  }

  .line {
    white-space: pre-wrap;
    word-break: break-word;
  }

  .commands {
    margin-bottom: 8px;
    color: var(--text-muted);
    word-break: break-all;
  }

  .header {
    display: block;
    width: calc(100% + 12px);
    margin: 0 -6px;
    padding: 0 6px;
    text-align: left;
    font: inherit;
    border-radius: 4px;
    user-select: text;
  }

  .header:not(:disabled):hover {
    background: var(--hover);
  }

  .header:disabled {
    cursor: text;
  }

  .location {
    font-weight: 500;
  }

  .severity.error,
  .line.error {
    color: var(--error);
  }

  .severity.warning {
    color: var(--warning);
  }

  .severity.note {
    color: var(--info);
  }

  .excerpt {
    color: var(--text-muted);
  }

  .context {
    color: var(--text-muted);
    font-style: italic;
  }

  .summary {
    margin-top: 8px;
    font-family: var(--font);
  }

  .summary.success {
    color: var(--success);
  }

  .summary.warning {
    color: var(--warning);
  }

  .summary.error {
    color: var(--error);
  }
</style>
