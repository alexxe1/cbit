import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

/**
 * WebKitGTK (Tauri's webview on Linux) preloads the CSS it saw on the last run before any
 * JavaScript. Vite can only produce a component's CSS once it has compiled the component, so it
 * answered with empty styles. This compiles the component first. Development only.
 * @returns {import("vite").Plugin}
 */
function compileComponentBeforeItsCss() {
  return {
    name: "cbit:compile-component-before-its-css",
    configureServer(server) {
      server.middlewares.use(async (req, _res, next) => {
        const url = /** @type {{ url?: string }} */ (req).url;
        const component = url?.match(/^([^?]+\.svelte)\?svelte&type=style/)?.[1];
        if (component) await server.transformRequest(component).catch(() => {});
        next();
      });
    },
  };
}

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [compileComponentBeforeItsCss(), sveltekit()],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      // flatpak/ holds local Flatpak builds, whose sandbox has symlink loops.
      ignored: ["**/src-tauri/**", "**/flatpak/**"],
    },
  },
}));
