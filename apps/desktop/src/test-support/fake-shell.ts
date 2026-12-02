import { mockIPC } from "@tauri-apps/api/mocks";

/** The desktop app's window, as far as opening links goes: the links it
 * was asked to hand to the system, in order, or `failure` when the system
 * cannot open them. Outside the window (in a browser) unless this is
 * called; the test setup leaves it after each test. */
export function fakeDesktopWindow(failure?: Error): { opened: string[] } {
  const window = { opened: [] as string[] };
  (globalThis as { isTauri?: boolean }).isTauri = true;
  mockIPC((command, args) => {
    if (command !== "plugin:opener|open_url") {
      throw new Error(`unexpected command ${command}`);
    }
    if (failure) {
      throw failure;
    }
    window.opened.push(String((args as { url: unknown }).url));
  });
  return window;
}
