<script lang="ts">
  import "@xterm/xterm/css/xterm.css";
  import { onMount } from "svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { themes } from "$lib/themes/themes.svelte";
  import { terminal } from "$lib/terminal.svelte";

  let container: HTMLDivElement;
  let used = $state(false);

  onMount(() => {
    terminal.attach(container);
    const observer = new ResizeObserver(() => terminal.resize());
    observer.observe(container);
    return () => observer.disconnect();
  });

  $effect(() => {
    if (terminal.running) used = true;
  });

  // Recolor when the theme or the code font changes.
  $effect(() => {
    void themes.current;
    void settings.values.codeFont;
    void settings.values.customFont;
    terminal.applyStyle();
  });
</script>

<div class="terminal" bind:this={container}>
  {#if !used && !terminal.running}<p class="empty">{i18n.t.panel.noTerminal}</p>{/if}
</div>

<style>
  .terminal {
    position: relative;
    height: 100%;
    padding: 4px 0 0 10px;
  }

  .empty {
    position: absolute;
    inset: 8px 12px auto;
    margin: 0;
    color: var(--text-muted);
    pointer-events: none;
  }

  /* xterm draws its own scrollbar area; keep it from adding a second one. */
  .terminal :global(.xterm-viewport) {
    background: transparent !important;
  }
</style>
