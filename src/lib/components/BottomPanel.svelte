<script lang="ts">
  import { Copy } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { bottomPanel, type PanelTab } from "$lib/panel.svelte";
  import { build } from "$lib/build/build.svelte";
  import ProblemsList from "./ProblemsList.svelte";
  import BuildLog from "./BuildLog.svelte";
  import TerminalView from "./TerminalView.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { terminal } from "$lib/terminal.svelte";

  // The Terminal tab is only there for programs that run inside cbit.
  const tabs = $derived<PanelTab[]>(
    settings.values.runIn === "integrated" || terminal.running ? ["problems", "buildLog", "terminal"] : ["problems", "buildLog"],
  );
  const problemCount = $derived(build.errorCount + build.warningCount);

  /** What the current tab shows, as text to paste in a message or a forum. */
  function panelText(): string {
    if (bottomPanel.activeTab === "problems") {
      return build.diagnostics
        .map((d) => `${d.file}${d.line > 0 ? `:${d.line}:${d.column}` : ""}: ${d.severity}: ${d.message}`)
        .join("\n");
    }
    const commands = build.command ? build.command.split("\n").map((command) => `$ ${command}`) : [];
    return [...commands, build.output].filter(Boolean).join("\n");
  }

  let copied = $state(false);
  async function copy() {
    const text = panelText();
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      // Some webviews don't allow the clipboard API; the old way still works there.
      const area = Object.assign(document.createElement("textarea"), { value: text });
      document.body.append(area);
      area.select();
      document.execCommand("copy");
      area.remove();
    }
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<section class="panel">
  <div class="tabs" role="tablist">
    {#each tabs as tab}
      <button
        class="tab"
        class:active={bottomPanel.activeTab === tab}
        role="tab"
        aria-selected={bottomPanel.activeTab === tab}
        onclick={() => bottomPanel.show(tab)}
      >
        {i18n.t.panel[tab]}
        {#if tab === "problems" && problemCount > 0}
          <span class="count" class:has-errors={build.errorCount > 0}>{problemCount}</span>
        {/if}
      </button>
    {/each}
    {#if bottomPanel.activeTab !== "terminal"}
      <button class="copy" onclick={copy} disabled={!panelText()}>
        <Copy size={13} strokeWidth={1.75} />
        <span aria-live="polite">{copied ? i18n.t.panel.copied : i18n.t.panel.copy}</span>
      </button>
    {/if}
  </div>

  <div class="content">
    {#if bottomPanel.activeTab === "problems"}
      <ProblemsList />
    {:else if bottomPanel.activeTab === "terminal" && tabs.includes("terminal")}
      <TerminalView />
    {:else}
      <BuildLog />
    {/if}
  </div>
</section>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    overflow: hidden;
  }

  .tabs {
    display: flex;
    gap: 18px;
    padding: 0 14px;
    border-bottom: 1px solid var(--border);
  }

  .copy {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-left: auto;
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .copy:hover:not(:disabled) {
    color: var(--text);
  }

  .copy:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 0 6px;
    color: var(--text-muted);
    border-bottom: 2px solid transparent;
  }

  .tab:hover {
    color: var(--text);
  }

  .tab.active {
    color: var(--text);
    border-bottom-color: var(--text);
  }

  .count {
    color: var(--warning);
    font-weight: 600;
  }

  .count.has-errors {
    color: var(--error);
  }

  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px 14px;
  }
</style>
