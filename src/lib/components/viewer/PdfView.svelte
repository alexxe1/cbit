<script lang="ts">
  import { onMount } from "svelte";
  import { Minus, Plus } from "@lucide/svelte";
  import * as pdfjs from "pdfjs-dist/legacy/build/pdf.mjs";
  import workerUrl from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
  import { format, i18n } from "$lib/i18n/i18n.svelte";
  import { readBytes } from "$lib/viewer/files";
  import { examErrorText } from "$lib/exam/errors";

  pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;

  let { path }: { path: string } = $props();

  const ZOOM_STEPS = [0.5, 0.67, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3];
  const GAP = 12;

  let scroller: HTMLDivElement;
  let pagesBox: HTMLDivElement;
  let pdf: pdfjs.PDFDocumentProxy | null = null;
  /** Size of each page at scale 1, to lay out every page before drawing any. */
  let sizes: { width: number; height: number }[] = [];
  let pageCount = $state(0);
  let currentPage = $state(1);
  /** null: fit the page to the width. */
  let zoom = $state<number | null>(null);
  let scale = $state(1);
  let error = $state<string | null>(null);
  let observer: IntersectionObserver | null = null;
  const drawn = new Set<number>();
  let layoutVersion = 0;

  const t = $derived(i18n.t.viewer);

  function fitScale() {
    const width = scroller.clientWidth - 2 * GAP;
    return sizes.length ? Math.max(0.25, width / sizes[0].width) : 1;
  }

  /** Lays the pages out as empty boxes; each is drawn when it scrolls into view. */
  function layout() {
    if (!pdf) return;
    layoutVersion++;
    scale = zoom ?? fitScale();
    drawn.clear();
    observer?.disconnect();
    pagesBox.replaceChildren();
    observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) draw(Number((entry.target as HTMLElement).dataset.page));
        }
      },
      { root: scroller, rootMargin: "400px 0px" },
    );
    sizes.forEach((size, index) => {
      const page = document.createElement("div");
      page.className = "page";
      page.dataset.page = String(index + 1);
      page.style.width = `${Math.floor(size.width * scale)}px`;
      page.style.height = `${Math.floor(size.height * scale)}px`;
      page.style.setProperty("--total-scale-factor", String(scale));
      page.style.setProperty("--scale-round-x", "1px");
      page.style.setProperty("--scale-round-y", "1px");
      pagesBox.append(page);
      observer!.observe(page);
    });
  }

  async function draw(number: number) {
    if (!pdf || drawn.has(number)) return;
    drawn.add(number);
    const version = layoutVersion;
    const page = await pdf.getPage(number);
    const box = pagesBox.querySelector<HTMLElement>(`[data-page="${number}"]`);
    if (!box || version !== layoutVersion) return;
    const viewport = page.getViewport({ scale });
    const ratio = window.devicePixelRatio || 1;
    const canvas = document.createElement("canvas");
    canvas.width = Math.floor(viewport.width * ratio);
    canvas.height = Math.floor(viewport.height * ratio);
    canvas.style.width = `${Math.floor(viewport.width)}px`;
    canvas.style.height = `${Math.floor(viewport.height)}px`;
    const text = document.createElement("div");
    text.className = "textLayer";
    box.replaceChildren(canvas, text);
    await page.render({ canvas, viewport, transform: ratio === 1 ? undefined : [ratio, 0, 0, ratio, 0, 0] }).promise;
    if (version !== layoutVersion) return;
    // A layer of invisible text over the drawing, so the text can be selected and copied.
    await new pdfjs.TextLayer({ textContentSource: page.streamTextContent(), container: text, viewport }).render();
  }

  function onScroll() {
    const middle = scroller.scrollTop + scroller.clientHeight / 3;
    const pages = pagesBox.children;
    for (let i = 0; i < pages.length; i++) {
      const page = pages[i] as HTMLElement;
      if (page.offsetTop + page.offsetHeight > middle) {
        currentPage = i + 1;
        return;
      }
    }
  }

  /** Keeps the same spot of the document in view across a zoom. */
  function setZoom(next: number | null) {
    const fraction = scroller.scrollTop / Math.max(1, scroller.scrollHeight);
    zoom = next;
    layout();
    scroller.scrollTop = fraction * scroller.scrollHeight;
  }

  function step(direction: 1 | -1) {
    const current = zoom ?? scale;
    const next =
      direction > 0 ? ZOOM_STEPS.find((z) => z > current + 0.01) : ZOOM_STEPS.findLast((z) => z < current - 0.01);
    if (next) setZoom(next);
  }

  /** Ctrl + wheel zooms the PDF here instead of the code. */
  function wheelZoom(node: HTMLElement) {
    let total = 0;
    const onWheel = (event: WheelEvent) => {
      if (!(event.ctrlKey || event.metaKey)) return;
      event.preventDefault();
      event.stopPropagation();
      total += event.deltaY;
      if (Math.abs(total) < 60) return;
      step(total < 0 ? 1 : -1);
      total = 0;
    };
    node.addEventListener("wheel", onWheel, { passive: false });
    return { destroy: () => node.removeEventListener("wheel", onWheel) };
  }

  onMount(() => {
    let destroyed = false;
    let task: ReturnType<typeof pdfjs.getDocument> | null = null;
    let resizeTimer: ReturnType<typeof setTimeout>;
    const resize = new ResizeObserver(() => {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(() => zoom === null && scroller.clientWidth > 0 && layout(), 150);
    });
    (async () => {
      try {
        const data = await readBytes(path);
        task = pdfjs.getDocument({ data });
        const loaded = await task.promise;
        if (destroyed) return;
        pdf = loaded;
        pageCount = loaded.numPages;
        for (let i = 1; i <= loaded.numPages; i++) {
          const viewport = (await loaded.getPage(i)).getViewport({ scale: 1 });
          sizes.push({ width: viewport.width, height: viewport.height });
        }
        layout();
        resize.observe(scroller);
      } catch (reason) {
        error = examErrorText(reason);
      }
    })();
    return () => {
      destroyed = true;
      resize.disconnect();
      observer?.disconnect();
      task?.destroy();
    };
  });
</script>

<div class="pdf">
  <div class="bar">
    {#if pageCount}<span class="muted">{format(t.page, { current: currentPage, total: pageCount })}</span>{/if}
    <span class="grow"></span>
    <button class="icon" title={t.zoomOut} aria-label={t.zoomOut} onclick={() => step(-1)}><Minus size={15} /></button>
    <span class="zoom">{Math.round(scale * 100)} %</span>
    <button class="icon" title={t.zoomIn} aria-label={t.zoomIn} onclick={() => step(1)}><Plus size={15} /></button>
    <button class="text-button" aria-pressed={zoom === null} onclick={() => setZoom(null)}>{t.fitWidth}</button>
  </div>
  <!-- Focusable so the keyboard can scroll it (arrows, Page Down). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="scroller" tabindex="0" role="region" aria-label={path.split(/[\\/]/).pop()} bind:this={scroller} onscroll={onScroll} use:wheelZoom>
    {#if error}<p class="error">{format(t.openError, { error })}</p>{/if}
    <div class="pages" bind:this={pagesBox}></div>
  </div>
</div>

<style>
  .pdf {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow: auto;
    background: var(--bg);
  }

  .pages {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 12px;
    width: fit-content;
    min-width: 100%;
  }

  /* Pages stay white, as printed, in either theme. */
  .pages :global(.page) {
    position: relative;
    flex-shrink: 0;
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
  }

  .pages :global(canvas) {
    display: block;
  }

  .error {
    margin: 16px;
    color: var(--error);
  }
</style>
