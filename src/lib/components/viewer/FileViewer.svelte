<script lang="ts">
  import "$lib/viewer/viewer.css";
  import type { OpenDocument } from "$lib/editor/workspace.svelte";
  import MarkdownView from "./MarkdownView.svelte";
  import ImageView from "./ImageView.svelte";

  let { doc, active }: { doc: OpenDocument; active: boolean } = $props();
</script>

<!-- Kept mounted while the tab is open, so switching tabs keeps the page and the scroll. -->
<div class="viewer" class:hidden={!active} tabindex="-1">
  {#if doc.path}
    {#if doc.viewer === "pdf"}
      <!-- pdf.js is large: it loads the first time a PDF opens. -->
      {#await import("./PdfView.svelte") then { default: PdfView }}
        <PdfView path={doc.path} />
      {/await}
    {:else if doc.viewer === "markdown"}
      <MarkdownView path={doc.path} {active} />
    {:else}
      <ImageView path={doc.path} />
    {/if}
  {/if}
</div>

<style>
  .viewer {
    position: absolute;
    inset: 0;
    outline: none;
  }

  .hidden {
    display: none;
  }
</style>
