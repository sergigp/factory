import type { ActivityEntry, Phase } from "../api/factory";
import { historySentence } from "./task-text";

export type ActivityFilter = "all" | "needs-you" | "phase-moves" | "failures";

export const ACTIVITY_FILTERS: readonly { filter: ActivityFilter; label: string }[] = [
  { filter: "all", label: "All" },
  { filter: "needs-you", label: "Needs you" },
  { filter: "phase-moves", label: "Phase moves" },
  { filter: "failures", label: "Failures" },
];

export interface ActivityRow {
  readonly at: string;
  /** The task's title, or its slug. */
  readonly title: string;
  readonly what: string;
  /** Shown in its colour after `what`; undefined for closed and cancelled. */
  readonly phase: Phase | undefined;
}

/** The history events that leave a task waiting on the human. */
const LEFT_WAITING_ON_YOU = ["needs-human", "round cap reached", "reported plan-gap", "merge failed"];

export function activityRow(activity: ActivityEntry): ActivityRow {
  const { entry } = activity;
  const base = { at: entry.at, title: activity.title ?? activity.task };
  switch (entry.kind) {
    case "history":
      if (entry.to === "closed" || entry.to === "cancelled") {
        return { ...base, what: entry.to, phase: undefined };
      }
      return entry.from !== entry.to
        ? { ...base, what: "moved to", phase: entry.to }
        : { ...base, what: historySentence(entry).replace(/\.$/, ""), phase: undefined };
    case "session":
      return { ...base, what: "agent started", phase: entry.phase };
    case "gate":
      return { ...base, what: entry.passed ? "checks passed in" : "checks failed in", phase: entry.phase };
    case "run-failed":
      return { ...base, what: `run failed: ${entry.message}`, phase: undefined };
  }
}

export function matchesFilter(activity: ActivityEntry, filter: ActivityFilter): boolean {
  const { entry } = activity;
  switch (filter) {
    case "all":
      return true;
    case "phase-moves":
      return entry.kind === "history";
    case "failures":
      return entry.kind === "run-failed" || (entry.kind === "gate" && !entry.passed);
    case "needs-you":
      return (
        entry.kind === "run-failed" ||
        (entry.kind === "history" && (LEFT_WAITING_ON_YOU.includes(entry.event) || (entry.event === "done" && entry.to === "ready-to-build")))
      );
  }
}

/** The `before` that reads the page after the oldest entry shown: a millisecond later, so entries sharing its time are read again, not lost. */
export function earlierPageBefore(oldest: ActivityEntry): string {
  return new Date(Date.parse(oldest.entry.at) + 1).toISOString();
}
