import type { Readiness } from "../api/factory";

/** Above the board of a project that is not ready: what it misses. */
export function ProjectNotReady({ readiness }: { readiness: Readiness }) {
  void readiness;
  return null;
}
