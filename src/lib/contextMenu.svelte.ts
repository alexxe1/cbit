export type MenuItem =
  | { label: string; run: () => void; shortcut?: string; danger?: boolean }
  | "separator";

class ContextMenu {
  items = $state.raw<MenuItem[]>([]);
  x = $state(0);
  y = $state(0);
  open = $derived(this.items.length > 0);
  /** Gets focus back when the menu closes, for keyboard users. */
  private opener: HTMLElement | null = null;

  show(event: MouseEvent, items: MenuItem[]) {
    event.preventDefault();
    event.stopPropagation();
    this.opener = event.currentTarget instanceof HTMLElement ? event.currentTarget : null;
    this.x = event.clientX;
    this.y = event.clientY;
    this.items = items;
  }

  close() {
    this.items = [];
    this.opener?.focus();
    this.opener = null;
  }
}

export const contextMenu = new ContextMenu();
