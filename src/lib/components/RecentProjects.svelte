<script lang="ts">
  import { X } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { parentDir, project } from "$lib/project/project.svelte";
  import { samePath } from "$lib/editor/workspace.svelte";

  const t = $derived(i18n.t.sidebar);
  // The open project is already in front of the user; the rest are what they'd switch to.
  const recent = $derived(
    settings.values.recentProjects.filter((file) => !project.current || !samePath(file, project.current.file)),
  );

  /** "/home/ana/facu/tp1/tp1.cbit" -> "tp1" */
  function projectName(file: string) {
    return (file.split(/[\\/]/).pop() ?? file).replace(/\.cbit$/i, "");
  }

  // Shown again: drop projects that were deleted or moved meanwhile.
  $effect(() => {
    project.pruneRecent();
  });
</script>

{#if recent.length > 0}
  <section class="recent" aria-labelledby="recent-title">
    <h2 id="recent-title">{t.recent}</h2>
    <ul>
      {#each recent as file (file)}
        {@const name = projectName(file)}
        <li>
          <button class="open" title={file} onclick={() => project.open(file)}>
            <span class="name">{name}</span>
            <span class="path">{parentDir(parentDir(file))}</span>
          </button>
          <button
            class="remove"
            title={format(t.removeRecent, { name })}
            aria-label={format(t.removeRecent, { name })}
            onclick={() => project.forgetRecent(file)}
          >
            <X size={13} strokeWidth={2.25} />
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  /* As wide as the New/Open buttons above; long lists scroll instead of pushing them away. */
  .recent {
    display: flex;
    flex-direction: column;
    width: min(320px, 100%);
    max-height: min(300px, 40vh);
    margin-top: 22px;
  }

  h2 {
    margin: 0 12px 6px;
    color: var(--text-muted);
    font-size: var(--text-sm);
    font-weight: 400;
  }

  ul {
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    scrollbar-width: thin;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    border-radius: var(--radius-control);
  }

  li:hover {
    background: var(--hover);
  }

  .open {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    padding: 6px 12px;
    text-align: left;
    border-radius: var(--radius-control);
  }

  .name,
  .path {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .path {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  /* Shows on hover or keyboard focus, so the list stays calm. */
  .remove {
    display: flex;
    margin-right: 6px;
    padding: 4px;
    color: var(--text-muted);
    border-radius: 4px;
    opacity: 0;
  }

  li:hover .remove,
  .remove:focus-visible {
    opacity: 1;
  }

  .remove:hover {
    color: var(--text);
    background: var(--active);
  }
</style>
