import { isTauri } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { readSettings } from "../api/settings";

/** What the app hands to the system: web pages and VS Code. */
const OPENED = ["http:", "https:", "vscode:"];

/** Where VS Code opens a folder or a file of the machine the factory
 * server runs on: over SSH when the settings name that machine's host,
 * and else as a path of this machine. */
export function editorUrl(path: string, sshHost: string | undefined): string {
  const place = (path.startsWith("/") ? path : `/${path}`).split("/").map(encodeURIComponent).join("/");
  return sshHost ? `vscode://vscode-remote/ssh-remote+${encodeURIComponent(sshHost)}${place}` : `vscode://file${place}`;
}

/** Whether `url` is a link the app opens: a web page or a VS Code address.
 * Anything else (no link at all, `javascript:`, a file) is not. */
export function isOpened(url: string): boolean {
  try {
    return OPENED.includes(new URL(url).protocol);
  } catch {
    return false;
  }
}

/** A file of a task's plan as a path of the server's machine. The plan is
 * named from its worktree unless the factory gave its whole path. */
export function planFilePath(worktree: string | undefined, plan: string | undefined, file: string): string {
  const folder = plan ?? "";
  const relative = folder !== "" && file.startsWith(`${folder}/`) ? file.slice(folder.length + 1) : file;
  const inPlan = folder === "" ? relative : `${folder}/${relative}`;
  return inPlan.startsWith("/") || !worktree ? inPlan : `${worktree}/${inPlan}`;
}

/** Opens a worktree, or a file in one, in VS Code. */
export function openInEditor(path: string): Promise<void> {
  return openOutside(editorUrl(path, readSettings().sshHost));
}

/** Hands a link to the system: the desktop app asks it to, a page in a
 * browser opens it as a link. A link the app does not open is ignored. */
export async function openOutside(url: string): Promise<void> {
  if (!isOpened(url)) {
    return;
  }
  if (isTauri()) {
    await openUrl(url);
  } else if (url.startsWith("vscode:")) {
    window.location.assign(url);
  } else {
    window.open(url, "_blank", "noopener");
  }
}
