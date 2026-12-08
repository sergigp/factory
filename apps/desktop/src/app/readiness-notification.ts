import type { Readiness } from "../api/factory";

/** What the system notification says when a project's readiness changes,
 * or undefined when it did not flip. */
export function readinessNotification(before: Readiness, after: Readiness): string | undefined {
  if (before.ready === after.ready) {
    return undefined;
  }
  return after.ready ? "Ready again: agents can start." : `Not ready: ${after.missing.join("; ")}`;
}
