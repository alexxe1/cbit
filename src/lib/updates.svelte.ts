import { isTauri } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { ask, message } from "@tauri-apps/plugin-dialog";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { playChime } from "$lib/chime";
import { workspace } from "$lib/editor/workspace.svelte";
import { settings } from "$lib/settings/settings.svelte";

type UpdateState = "idle" | "checking" | "up-to-date" | "available" | "downloading" | "failed";

/**
 * New versions come from the latest GitHub release. cbit only tells the user; installing waits
 * until they say so, since an update restarts the app (not something to do in the middle of an exam).
 */
class Updates {
  state = $state<UpdateState>("idle");
  /** The version installed. */
  current = $state<string | null>(null);
  /** The version that can be installed. */
  available = $state<string | null>(null);
  /** 0 to 1, while downloading. */
  progress = $state(0);
  /** The corner notice: only after the automatic check, and until the user answers it. */
  toastOpen = $state(false);
  private update: Update | null = null;

  async loadCurrentVersion() {
    if (isTauri()) this.current ??= await getVersion();
  }

  dismissToast() {
    this.toastOpen = false;
  }

  /** `announce`: a check nobody asked for, so a found update has to get noticed. */
  async check({ announce = false } = {}) {
    if (settings.examLocked) return;
    if (!isTauri() || !settings.selfUpdates || this.state === "checking" || this.state === "downloading") return;
    await this.loadCurrentVersion();
    this.state = "checking";
    try {
      this.update = await check();
      this.available = this.update?.version ?? null;
      this.state = this.update ? "available" : "up-to-date";
      if (announce && this.update) {
        this.toastOpen = true;
        playChime();
      }
    } catch (error) {
      console.warn("Couldn't check for updates:", error);
      this.state = "failed";
    }
  }

  /** Asks, saves what the user wants saved, downloads, installs and restarts cbit. */
  async install() {
    const update = this.update;
    if (!update) return;
    const t = i18n.t.updates;
    const notes = update.body?.trim();
    const confirmed = await ask(t.question + (notes ? `\n\n${t.changes}\n${notes}` : ""), {
      title: format(t.title, { version: update.version }),
      okLabel: t.install,
      cancelLabel: t.later,
    });
    this.toastOpen = false;
    if (!confirmed || !(await workspace.confirmQuit())) return;

    this.state = "downloading";
    this.progress = 0;
    let total = 0;
    let downloaded = 0;
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") total = event.data.contentLength ?? 0;
        if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          this.progress = total ? downloaded / total : 0;
        }
      });
      await relaunch();
    } catch (error) {
      this.state = "available";
      await message(format(t.failed, { error: String(error) }), { title: "cbit", kind: "error" });
    }
  }
}

export const updates = new Updates();
