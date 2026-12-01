<script lang="ts">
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
