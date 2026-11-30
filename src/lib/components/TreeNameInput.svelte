<script lang="ts">
  import { File, Folder } from "@lucide/svelte";
  import { i18n } from "$lib/i18n/i18n.svelte";

  let {
    kind,
    initial = "",
    indent,
    label,
    onsubmit,
    oncancel,
  }: {
    kind: "file" | "folder";
    initial?: string;
    indent: number;
    label: string;
    /** Returns an error code, or null when done. */
    onsubmit: (name: string) => Promise<string | null>;
    oncancel: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally (only the starting value is wanted)
  let name = $state(initial);
  let error = $state("");
  let busy = false;

  /** Focuses and selects the name without its extension, so typing replaces just that. */
  function focusName(node: HTMLInputElement) {
    node.focus();
    const dot = node.value.lastIndexOf(".");
    node.setSelectionRange(0, dot > 0 ? dot : node.value.length);
  }

  async function submit() {
    const value = name.trim();
    if (!value || value === initial) {
      oncancel();
      return;
    }
    if (/[\\/]/.test(value)) {
      error = i18n.t.sidebar.invalidFileName;
      return;
    }
    busy = true;
    const failure = await onsubmit(value);
    busy = false;
    if (failure === "already-exists") error = i18n.t.sidebar.nameExists;
    else if (failure) error = failure;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") submit();
    if (event.key === "Escape") oncancel();
  }
</script>

<div class="field" style:padding-left="{indent}px">
  <span class="icon">
    {#if kind === "folder"}<Folder size={15} strokeWidth={1.75} />{:else}<File size={15} strokeWidth={1.75} />{/if}
  </span>
  <input
    name="tree-entry-name"
    bind:value={name}
    placeholder={kind === "folder" ? i18n.t.sidebar.newFolderPlaceholder : i18n.t.sidebar.newFilePlaceholder}
    aria-label={label}
    aria-invalid={!!error}
    aria-describedby="tree-name-error"
    spellcheck="false"
    autocomplete="off"
    oninput={() => (error = "")}
    onkeydown={onKeydown}
    onblur={() => !busy && !error && submit()}
    {@attach focusName}
  />
</div>
<p id="tree-name-error" class="error" style:padding-left="{indent + 21}px" aria-live="polite">{error}</p>

<style>
  .field {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 8px 2px 0;
  }

  .icon {
    display: flex;
    color: var(--text-muted);
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 3px 6px;
    color: var(--text);
    font: inherit;
    background: var(--surface);
    border: 1px solid var(--focus);
    border-radius: var(--radius-control);
    outline: none; /* the focus color is already the border */
  }

  input[aria-invalid="true"] {
    border-color: var(--error);
  }

  .error {
    margin: 2px 8px 4px 0;
    color: var(--error);
    font-size: var(--text-sm);
  }

  .error:empty {
    display: none;
  }
</style>
