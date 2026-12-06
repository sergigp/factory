import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],

  // Relative asset paths, so the build works wherever it is served from:
  // the desktop app's window, or the factory server's `/`.
  base: "./",

  // The tests run on the fake factory: there is no server to talk to. The
  // screens are rendered in jsdom, a browser's DOM without a browser.
  test: {
    env: { VITE_FACTORY: "fake" },
    environment: "jsdom",
    setupFiles: ["src/test-setup.ts"],
    // Vitest empties stylesheets unless asked: design-tokens.test.ts reads this one.
    css: { include: [/App\.css/] },
    // Node 25+ has a global localStorage of its own, on by default, which
    // without --localstorage-file is an empty object shadowing jsdom's.
    // Off in the workers, whatever Node runs them (Node 24 has the flag too).
    execArgv: ["--no-experimental-webstorage"],
    coverage: {
      include: ["src/**/*.{ts,tsx}"],
      exclude: ["src/test-setup.ts", "src/test-support/**"],
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
