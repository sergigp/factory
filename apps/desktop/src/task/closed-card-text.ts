import type { HistoryEntry, Phase, PlanSource, TaskDetail } from "../api/factory";

/** The moves to closed that follow a merge: the factory's, one outside it, or the human's. */
const MERGING_EVENTS = ["merged", "merged outside", "closed"];

export interface ClosedOutcome {
  readonly kind: "merged" | "closed" | "cancelled";
  /** "✓ Merged", "Closed", "✕ Cancelled". */
  readonly title: string;
  /** "7 Dec 16:30 · squashed into main · worktree and branch removed", "by you · 6 Dec · branch kept". */
  readonly line: string;
}

export interface ClosedFigure {
  readonly value: string;
  readonly label: string;
}

/** The move that took a closed or cancelled task to where it is; undefined for any other. */
export function endEntry(history: readonly HistoryEntry[], phase: Phase): HistoryEntry | undefined {
  return phase === "closed" || phase === "cancelled" ? history.findLast((entry) => entry.to === phase && entry.from !== phase) : undefined;
}

/** Whether the task's pull request merged, as its status or the move that closed it says. */
export function isMerged({ task, history }: TaskDetail): boolean {
  const event = endEntry(history, task.phase)?.event;
  if (event === "pull request closed" || task.phase === "cancelled") {
    return false;
  }
  return task.pull_request_status?.state === "merged" || (task.phase === "closed" && event !== undefined && MERGING_EVENTS.includes(event));
}

export function closedOutcome(_detail: TaskDetail, _source: PlanSource | undefined): ClosedOutcome {
  return { kind: "closed", title: "", line: "" };
}

/** Agent time, cost, and findings ("9 findings" / "all decided") when there are some. */
export function closedFigures(_detail: TaskDetail): readonly ClosedFigure[] {
  return [];
}
