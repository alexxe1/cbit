<script lang="ts">
  import { tick } from "svelte";
  import { contextMenu, type MenuItem } from "$lib/contextMenu.svelte";

  let menu = $state<HTMLDivElement>();
  let left = $state(0);
  let top = $state(0);

  // Open at the pointer, flipped if it would go past the window edge, and focus the first item.
  $effect(() => {
    if (!contextMenu.open) return;
    left = contextMenu.x;
    top = contextMenu.y;
    tick().then(() => {
      if (!menu) return;
      const rect = menu.getBoundingClientRect();
      if (left + rect.width > innerWidth) left = Math.max(4, left - rect.width);
      if (top + rect.height > innerHeight) top = Math.max(4, top - rect.height);
      menu.querySelector<HTMLButtonElement>("button")?.focus();
    });
  });

  function run(item: MenuItem) {
    if (item === "separator") return;
    contextMenu.close();
    item.run();
  }

  function onKeydown(event: KeyboardEvent) {
    if (!contextMenu.open || !menu) return;
    const buttons = [...menu.querySelectorAll<HTMLButtonElement>("button")];
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (event.key === "Escape") {
      contextMenu.close();
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      buttons[(index + step + buttons.length) % buttons.length]?.focus();
    }
  }

  function onPointerDown(event: PointerEvent) {
    if (contextMenu.open && !menu?.contains(event.target as Node)) contextMenu.close();
  }
</script>

<svelte:window onkeydown={onKeydown} onpointerdown={onPointerDown} onblur={() => contextMenu.close()} />

{#if contextMenu.open}
  <div class="menu" role="menu" bind:this={menu} style:left="{left}px" style:top="{top}px">
    {#each contextMenu.items as item}
      {#if item === "separator"}
        <div class="separator" role="separator"></div>
      {:else}
        <button role="menuitem" class:danger={item.danger} onclick={() => run(item)}>
          {item.label}
          {#if item.shortcut}<kbd>{item.shortcut}</kbd>{/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .menu {
    position: fixed;
    z-index: 100;
    display: flex;
    flex-direction: column;
    min-width: 180px;
    padding: 4px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }

  button {
    display: flex;
    justify-content: space-between;
    gap: 24px;
    padding: 6px 10px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  button:hover,
  button:focus-visible {
    background: var(--hover);
    outline: none;
  }

  kbd {
    color: var(--text-muted);
    font-family: inherit;
    font-size: var(--text-sm);
  }

  .danger {
    color: var(--error);
  }

  .separator {
    height: 1px;
    margin: 4px 6px;
    background: var(--border);
  }
</style>
