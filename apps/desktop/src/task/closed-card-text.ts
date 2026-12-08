import type { PlanSource, TaskDetail } from "../api/factory";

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

export function closedOutcome(_detail: TaskDetail, _source: PlanSource | undefined): ClosedOutcome {
  return { kind: "closed", title: "", line: "" };
}

/** Agent time, cost, and findings ("9 findings" / "all decided") when there are some. */
export function closedFigures(_detail: TaskDetail): readonly ClosedFigure[] {
  return [];
}
