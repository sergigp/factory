import { isTauri } from "@tauri-apps/api/core";

/** Where `factory serve` listens when nothing says otherwise. */
export const LOCAL_SERVER = "http://127.0.0.1:7777";

const KEY = "factory.settings";

/** What the app keeps on this machine. Nothing else is stored here: the
 * tasks are on the server. */
export interface Settings {
  /** The factory server's address. Undefined is the default one. */
  serverAddress: string | undefined;
  /** The SSH host of the machine the server runs on, as `ssh <host>`
   * reaches it. Undefined when the server is on this machine. */
  sshHost: string | undefined;
}

/** Where to keep the settings: the browser's `localStorage`, or a stand-in. */
export type SettingsStorage = Pick<Storage, "getItem" | "setItem">;

/** The settings as they were last saved. Anything unreadable is the default. */
export function readSettings(
  storage: SettingsStorage | undefined = browserStorage(),
): Settings {
  try {
    const saved: unknown = JSON.parse(storage?.getItem(KEY) ?? "{}");
    const fields =
      // JSON says `null` for nothing: it is no object of fields.
      // eslint-disable-next-line no-restricted-syntax
      typeof saved === "object" && saved !== null
        ? (saved as Record<string, unknown>)
        : {};
    return {
      serverAddress: text(fields.serverAddress),
      sshHost: text(fields.sshHost),
    };
  } catch {
    return { serverAddress: undefined, sshHost: undefined };
  }
}

export function saveSettings(
  settings: Settings,
  storage: SettingsStorage | undefined = browserStorage(),
): void {
  const kept: Settings = {
    serverAddress: text(settings.serverAddress),
    sshHost: text(settings.sshHost),
  };
  storage?.setItem(KEY, JSON.stringify(kept));
}

/** Where the front end runs, for what the default server depends on. */
export interface Surroundings {
  /** `VITE_FACTORY_SERVER`, when the build or the development server has it. */
  named: string | undefined;
  /** In the desktop app's window. */
  tauri: boolean;
  /** Served by the front end's development server. */
  dev: boolean;
  /** The origin of the page; undefined where there is no page. */
  origin: string | undefined;
}

/** The address the app talks to: the one in the settings, or the default.
 * One written without a scheme (`lab:7777`) is taken as `http://`, as the
 * command line takes it. */
export function serverAddress(
  settings: Settings,
  fallback: string = defaultServerAddress(),
): string {
  const address = (settings.serverAddress ?? fallback).replace(/\/+$/, "");
  return /^[a-z][a-z0-9+.-]*:\/\//i.test(address)
    ? address
    : `http://${address}`;
}

/** The settings the app runs on. A page the server serves talks to that
 * server and no other, whatever address was saved. */
export function effectiveSettings(
  settings: Settings,
  where: Surroundings = surroundings(),
): Settings {
  return servedByServer(where)
    ? { ...settings, serverAddress: undefined }
    : settings;
}

/** Whether the page comes from the factory server itself: the web UI in a
 * browser. The desktop app's window carries its own copy of the front end,
 * and the development server is not the factory's: those two have to be
 * told where the server is. */
export function servedByServer(where: Surroundings = surroundings()): boolean {
  return (
    where.named === undefined && !where.tauri && !where.dev && where.origin !== undefined
  );
}

/** The server of the page itself when the server serves it. The desktop
 * app's window and the development server are not served by it: they talk
 * to a server on this machine, or to the one `VITE_FACTORY_SERVER` names. */
export function defaultServerAddress(
  where: Surroundings = surroundings(),
): string {
  if (where.named) {
    return where.named;
  }
  return servedByServer(where) && where.origin !== undefined
    ? where.origin
    : LOCAL_SERVER;
}

export function surroundings(): Surroundings {
  return {
    named: text(import.meta.env.VITE_FACTORY_SERVER),
    tauri: isTauri(),
    dev: import.meta.env.DEV,
    origin: typeof window === "undefined" ? undefined : window.location.origin,
  };
}

function browserStorage(): SettingsStorage | undefined {
  try {
    return typeof window === "undefined" ? undefined : window.localStorage;
  } catch {
    return undefined;
  }
}

function text(value: unknown): string | undefined {
  return typeof value === "string" && value.trim() !== "" ? value.trim() : undefined;
}
