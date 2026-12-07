export function isMacPlatform(platform: string): boolean {
  return platform.includes("Mac");
}

/** "⌘↵" on macOS, "Ctrl+↵" elsewhere. */
export function submitShortcutLabel(mac: boolean): string {
  return mac ? "⌘↵" : "Ctrl+↵";
}

export function isSubmitShortcut(event: { key: string; metaKey: boolean; ctrlKey: boolean }, mac: boolean): boolean {
  return event.key === "Enter" && (mac ? event.metaKey : event.ctrlKey);
}
