<script lang="ts">
  import { i18n } from "$lib/i18n/i18n.svelte";

  type Tab = "problems" | "output" | "buildLog";
  const tabs: Tab[] = ["problems", "output", "buildLog"];

  let activeTab = $state<Tab>("problems");
</script>

<section class="panel">
  <div class="tabs" role="tablist">
    {#each tabs as tab}
      <button
        class="tab"
        class:active={activeTab === tab}
        role="tab"
        aria-selected={activeTab === tab}
        onclick={() => (activeTab = tab)}
      >
        {i18n.t.panel[tab]}
      </button>
    {/each}
  </div>

  <div class="content">
    {#if activeTab === "problems"}
      {i18n.t.panel.noProblems}
    {:else if activeTab === "output"}
      {i18n.t.panel.noOutput}
    {:else}
      {i18n.t.panel.noBuildLog}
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

  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px 14px;
    color: var(--text-muted);
    user-select: text;
  }
</style>
