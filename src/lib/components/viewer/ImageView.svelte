<script lang="ts">
  import { onMount } from "svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { imageUrl } from "$lib/viewer/files";
  import { examErrorText } from "$lib/exam/errors";

  let { path }: { path: string } = $props();

  let url = $state<string | null>(null);
  let error = $state<string | null>(null);
  /** Fit to the tab, or the image's own size. */
  let actualSize = $state(false);
  let size = $state<{ width: number; height: number } | null>(null);

  const t = $derived(i18n.t.viewer);

  onMount(() => {
    let created: string | null = null;
    imageUrl(path)
      .then((u) => (url = created = u))
      .catch((reason) => (error = examErrorText(reason)));
    return () => {
      if (created) URL.revokeObjectURL(created);
    };
  });
</script>

<div class="image">
  <div class="bar">
    {#if size}<span class="muted">{size.width} × {size.height} px</span>{/if}
    <span class="grow"></span>
    <button class="text-button" aria-pressed={!actualSize} onclick={() => (actualSize = !actualSize)}>
      {t.fitImage}
    </button>
  </div>
  <!-- Focusable so the keyboard can scroll it (arrows, Page Down). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scroller" tabindex="0" role="region" aria-label={path.split(/[\\/]/).pop()} class:fit={!actualSize}>
    {#if error}<p class="error">{format(t.openError, { error })}</p>{/if}
    {#if url}
      <img
        src={url}
        alt={path.split(/[\\/]/).pop()}
        onload={(event) => {
          const img = event.currentTarget as HTMLImageElement;
          size = { width: img.naturalWidth, height: img.naturalHeight };
        }}
      />
    {/if}
  </div>
</div>

<style>
  .image {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: grid;
    padding: 12px;
    background: var(--bg);
  }

  /* Auto margins center the image but, unlike place-items, never push it past the top-left edge. */
  img {
    margin: auto;
  }

  /* The cell is held to the tab's size, so the image can shrink into it. */
  .scroller.fit {
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
  }

  .fit img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  .error {
    color: var(--error);
  }
</style>
