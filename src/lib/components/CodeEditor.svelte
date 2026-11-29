<script lang="ts">
  import { onMount } from "svelte";
  import { EditorView } from "@codemirror/view";
  import { workspace } from "$lib/editor/workspace.svelte";

  let container: HTMLDivElement;

  // A single view for all tabs: switching tabs swaps its EditorState,
  // which keeps each file's undo history and cursor position.
  onMount(() => {
    const view = new EditorView({ parent: container });
    workspace.attach(view);

    return () => {
      workspace.detach();
      view.destroy();
    };
  });
</script>

<div class="code-editor" bind:this={container}></div>

<style>
  .code-editor {
    height: 100%;
  }
</style>
