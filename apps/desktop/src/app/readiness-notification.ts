import type { Readiness } from "../api/factory";

/** What the system notification says when a project's readiness changes,
 * or null when it did not flip. */
export function readinessNotification(before: Readiness, after: Readiness): string | null {
  return before.ready && !after.ready ? `Not ready: ${after.missing.join("; ")}` : null;
}
