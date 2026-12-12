import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { format, i18n } from "$lib/i18n/i18n.svelte";
import { notice } from "$lib/notice.svelte";

/** Exam mode prototype: closes other programs' windows and logs it (see watchdog.rs). */
class Watchdog {
  active = $state(false);
  private listening = false;

  async start() {
    if (!isTauri()) return;
    if (!this.listening) {
      this.listening = true;
      await listen<{ program: string; title: string }>("watchdog://closed", (event) => {
        notice.show(format(i18n.t.watchdog.closed, { program: event.payload.program }));
      });
    }
    const log = await invoke<string>("watchdog_start");
    this.active = true;
    notice.show(format(i18n.t.watchdog.started, { log }));
  }

  async stop() {
    const summary = await invoke<{ closed: number; log: string } | null>("watchdog_stop");
    this.active = false;
    if (summary) notice.show(format(i18n.t.watchdog.stopped, { count: String(summary.closed), log: summary.log }));
  }

  checking = $state(false);

  async labCheck() {
    if (!isTauri() || this.checking) return;
    this.checking = true;
    notice.show(i18n.t.watchdog.checking);
    try {
      const report = await invoke<string>("lab_check");
      notice.show(format(i18n.t.watchdog.checked, { report }));
    } catch (error) {
      notice.show(String(error));
    } finally {
      this.checking = false;
    }
  }
}

export const watchdog = new Watchdog();
