<script lang="ts">
  import { onMount } from "svelte";
  import { EditorView } from "@codemirror/view";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { settings } from "$lib/settings/settings.svelte";

  let container: HTMLDivElement;
  let view = $state.raw<EditorView>();

  // A single view for all tabs: switching tabs swaps its EditorState,
  // which keeps each file's undo history and cursor position.
  onMount(() => {
    view = new EditorView({ parent: container });
    workspace.attach(view);

    return () => {
      workspace.detach();
      view?.destroy();
    };
  });

  // The code font comes from CSS variables, which CodeMirror doesn't watch: zooming left the line
  // numbers at the old line height. A change to its content element makes it measure the lines
  // again; once more when a newly chosen font has loaded.
  $effect(() => {
    const { fontSize, codeFont, customFont, ligatures } = settings.values;
    if (!view) return;
    const content = view.contentDOM;
    const font = `${fontSize} ${codeFont} ${customFont} ${ligatures}`;
    content.dataset.codeFont = font;
    document.fonts.ready.then(() => (content.dataset.codeFontLoaded = font));
  });
</script>

<div class="code-editor" bind:this={container}></div>

<style>
  .code-editor {
    height: 100%;
  }
</style>
