<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import MarkdownIt from "markdown-it";
  import { Pencil } from "@lucide/svelte";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { workspace } from "$lib/editor/workspace.svelte";
  import { settings } from "$lib/settings/settings.svelte";
  import { examErrorText } from "$lib/exam/errors";
  import { dirOf, imageUrl, resolvePath } from "$lib/viewer/files";

  let { path, active }: { path: string; active: boolean } = $props();

  // Raw HTML stays text: a Markdown file could otherwise run scripts inside cbit.
  const markdown = new MarkdownIt({ html: false, linkify: true });

  let content: HTMLElement;
  let html = $state("");
  let error = $state<string | null>(null);
  let urls: string[] = [];

  const t = $derived(i18n.t.viewer);

  async function load() {
    try {
      const file = await invoke<{ contents: string }>("read_text_file", { path });
      html = markdown.render(file.contents);
      error = null;
    } catch (reason) {
      error = examErrorText(reason);
    }
  }

  /** "Criterios de corrección" -> "criterios-de-corrección", as GitHub makes heading anchors. */
  function addAnchors() {
    const used = new Set<string>();
    for (const heading of content.querySelectorAll("h1, h2, h3, h4, h5, h6")) {
      const base = (heading.textContent ?? "").trim().toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, "").replace(/\s+/g, "-");
      let id = base;
      for (let n = 1; used.has(id); n++) id = `${base}-${n}`;
      used.add(id);
      heading.id = id;
    }
  }

  /** Images next to the file load from disk once the HTML is in place. */
  async function loadImages() {
    for (const url of urls) URL.revokeObjectURL(url);
    urls = [];
    for (const img of content.querySelectorAll<HTMLImageElement>("img[src]")) {
      const src = img.getAttribute("src") ?? "";
      if (/^[a-z]+:/i.test(src)) continue;
      try {
        const url = await imageUrl(resolvePath(dirOf(path), src));
        urls.push(url);
        img.src = url;
      } catch {
        img.alt ||= src;
      }
    }
  }

  /** Links never navigate cbit's own page: web links open in the browser, files open in cbit. */
  function onClick(event: MouseEvent) {
    const link = (event.target as HTMLElement).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (href.startsWith("#")) {
      document.getElementById(decodeURIComponent(href.slice(1)))?.scrollIntoView();
    } else if (/^(https?|mailto):/i.test(href)) {
      if (!settings.examLocked) openUrl(href);
    } else if (!/^[a-z]+:/i.test(href)) {
      workspace.openPath(resolvePath(dirOf(path), href.split("#")[0]));
    }
  }

  // Again when the tab comes back or the file is saved: it may have changed.
  $effect(() => {
    if (active) load();
  });

  $effect(() => {
    const saved = workspace.lastSave;
    if (saved && saved.path === path) load();
  });

  $effect(() => {
    if (html !== undefined && content) {
      addAnchors();
      loadImages();
    }
  });
</script>

<div class="markdown">
  <div class="bar">
    <span class="grow"></span>
    <!-- In an exam a Markdown file is material: read only. -->
    {#if !settings.examLocked}
      <button class="text-button" onclick={() => workspace.openPath(path, { asText: true })}>
        <Pencil size={13} />
        {t.editMarkdown}
      </button>
    {/if}
  </div>
  <!-- Focusable so the keyboard can scroll it (arrows, Page Down). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scroller" tabindex="0" role="region" aria-label={path.split(/[\\/]/).pop()}>
    {#if error}<p class="error">{format(t.openError, { error })}</p>{/if}
    <!-- Clicks are caught here for the links inside, which keep their own keyboard behavior. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
    <article bind:this={content} onclick={onClick}>{@html html}</article>
  </div>
</div>

<style>
  .markdown {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .text-button {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow: auto;
    user-select: text;
  }

  article {
    max-width: 780px;
    margin: 0 auto;
    padding: 20px 28px 40px;
    font-size: var(--text-code);
    line-height: 1.6;
    overflow-wrap: anywhere;
  }

  article :global(h1),
  article :global(h2),
  article :global(h3),
  article :global(h4) {
    margin: 1.4em 0 0.5em;
    line-height: 1.25;
    font-weight: 600;
  }

  article :global(h1) {
    font-size: 1.7em;
  }

  article :global(h2) {
    font-size: 1.35em;
    padding-bottom: 0.2em;
    border-bottom: 1px solid var(--border);
  }

  article :global(h3) {
    font-size: 1.15em;
  }

  article :global(:first-child) {
    margin-top: 0;
  }

  article :global(p),
  article :global(ul),
  article :global(ol),
  article :global(pre),
  article :global(table),
  article :global(blockquote) {
    margin: 0 0 1em;
  }

  article :global(a) {
    color: var(--info);
  }

  article :global(code) {
    padding: 0.1em 0.35em;
    font-family: var(--font-mono);
    font-size: 0.92em;
    background: var(--bg);
    border-radius: 4px;
  }

  article :global(pre) {
    padding: 10px 12px;
    overflow-x: auto;
    background: var(--bg);
    border-radius: var(--radius-control);
  }

  article :global(pre code) {
    padding: 0;
    background: none;
  }

  article :global(blockquote) {
    padding-left: 12px;
    color: var(--text-muted);
    border-left: 3px solid var(--border);
  }

  article :global(table) {
    border-collapse: collapse;
  }

  article :global(th),
  article :global(td) {
    padding: 5px 10px;
    border: 1px solid var(--border);
  }

  article :global(img) {
    max-width: 100%;
  }

  article :global(hr) {
    border: none;
    border-top: 1px solid var(--border);
  }

  .error {
    margin: 16px;
    color: var(--error);
  }
</style>
