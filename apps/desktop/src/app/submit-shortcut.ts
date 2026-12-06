export function isMacPlatform(platform: string): boolean {
  return false;
}

/** "⌘↵" on macOS, "Ctrl+↵" elsewhere. */
export function submitShortcutLabel(mac: boolean): string {
  return "";
}

export function isSubmitShortcut(event: { key: string; metaKey: boolean; ctrlKey: boolean }, mac: boolean): boolean {
  return false;
}
