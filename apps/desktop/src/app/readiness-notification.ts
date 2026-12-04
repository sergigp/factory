import type { Readiness } from "../api/factory";

/** What the system notification says when a project's readiness changes,
 * or null when it did not flip. */
export function readinessNotification(before: Readiness, after: Readiness): string | null {
  if (before.ready === after.ready) {
    return null;
  }
  return after.ready ? "Ready again: agents can start." : `Not ready: ${after.missing.join("; ")}`;
}
