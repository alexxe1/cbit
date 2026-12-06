import { invoke, isTauri } from "@tauri-apps/api/core";
import { languageServer } from "$lib/editor/languageServer.svelte";
import { settings } from "$lib/settings/settings.svelte";
import { build } from "./build.svelte";

export type CompilerInfo = {
  /** The C compiler; the C++ one sits next to it. */
  path: string;
  /** "gcc 13.3.0". */
  name: string;
  /** What cbit uses when nothing is chosen. */
  automatic: boolean;
};

class Compilers {
  list = $state.raw<CompilerInfo[]>([]);
  loaded = $state(false);
  searching = $state(false);
  /** The compilers someone could pick instead of the automatic one. */
  others = $derived(this.list.filter((compiler) => !compiler.automatic));

  async search() {
    if (!isTauri() || this.searching) return;
    this.searching = true;
    try {
      this.list = await invoke<CompilerInfo[]>("list_compilers");
      this.loaded = true;
    } finally {
      this.searching = false;
    }
  }

  /** "" is automatic. The build, the status bar and clangd follow the new compiler. */
  async choose(path: string) {
    await settings.set("compiler", path);
    await build.detectCompiler();
    await languageServer.compilerChanged();
  }
}

export const compilers = new Compilers();
