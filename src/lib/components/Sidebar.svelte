<script lang="ts">
  import { FileCode, FileType } from "@lucide/svelte";
</script>

<!-- TODO: build the tree from the project folder. -->
<nav class="tree">
  <div class="project">tp1-punteros</div>

  <div class="row selected"><FileCode size={15} strokeWidth={1.75} /> main.c</div>
  <div class="row"><FileCode size={15} strokeWidth={1.75} /> lista.c</div>
  <div class="row"><FileType size={15} strokeWidth={1.75} /> lista.h</div>
</nav>

<style>
  .tree {
    height: 100%;
    padding: 2px 0;
    overflow-y: auto;
  }

  .project {
    padding: 6px 8px 8px;
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 8px;
    color: var(--text-muted);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .row:hover {
    color: var(--text);
    background: var(--hover);
  }

  .row.selected {
    color: var(--text);
    background: var(--active);
  }
</style>
