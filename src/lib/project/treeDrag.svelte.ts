import { project, type Entry } from "./project.svelte";

const DRAG_THRESHOLD = 5;

/**
 * Drag and drop inside the project tree, with pointer events (HTML5 drag and drop clashes with
 * Tauri's file drop). Rows that accept drops carry `data-drop="<folder path>"`.
 */
class TreeDrag {
  source = $state.raw<Entry | null>(null);
  active = $state(false);
  /** Folder under the pointer that would receive the drop, if the move is valid. */
  target = $state<string | null>(null);
  x = $state(0);
  y = $state(0);
  private startX = 0;
  private startY = 0;
  /** A click fires on the row after dropping it on itself; this swallows it. */
  justDropped = false;

  press(event: PointerEvent, entry: Entry) {
    if (event.button !== 0) return;
    this.source = entry;
    this.startX = event.clientX;
    this.startY = event.clientY;
    this.justDropped = false;
  }

  move(event: PointerEvent) {
    if (!this.source) return;
    if (!this.active && Math.hypot(event.clientX - this.startX, event.clientY - this.startY) < DRAG_THRESHOLD) {
      return;
    }
    this.active = true;
    this.x = event.clientX;
    this.y = event.clientY;
    window.getSelection()?.removeAllRanges();

    const row = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>("[data-drop]");
    const dir = row?.dataset.drop ?? null;
    this.target = dir && project.canMoveInto(this.source.path, dir) ? dir : null;
  }

  async release() {
    const { source, target, active } = this;
    this.source = null;
    this.active = false;
    this.target = null;
    this.justDropped = active;
    if (active && source && target) await project.moveInto(source.path, target);
  }
}

export const treeDrag = new TreeDrag();
