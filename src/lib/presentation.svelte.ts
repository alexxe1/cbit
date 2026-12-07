import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";

/** How much bigger everything gets on the projector. */
const ZOOM = 1.5;

/** Presentation mode: the whole interface grows and the project tree hides, for a projector. */
class Presentation {
  active = $state(false);

  async toggle() {
    this.active = !this.active;
    // The webview's own zoom scales everything (menus, terminal, dialogs), not just the code.
    if (isTauri()) await getCurrentWebview().setZoom(this.active ? ZOOM : 1);
  }
}

export const presentation = new Presentation();
