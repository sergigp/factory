import type { HistoryEntry, Phase, PlanSource, TaskDetail } from "../api/factory";
import { lasted, shortDate, timeOfDay } from "../app/time";
import { count } from "../board/count";
import { dollars, phaseUsage } from "./usage";

/** The moves to closed that follow a merge: the factory's, one outside it, or the human's. */
const MERGING_EVENTS = ["merged", "merged outside", "closed"];

/** How the factory's merge method reads. */
const METHODS: Record<string, string> = { squash: "squashed", merge: "merged", rebase: "rebased" };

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

export function closedOutcome(detail: TaskDetail, source: PlanSource | undefined): ClosedOutcome {
  const { task, history } = detail;
  const ending = endEntry(history, task.phase);
  const at = ending?.at ?? task.updated_at;
  if (task.phase === "cancelled") {
    const kept = task.kept_branch ? " · branch kept" : "";
    return { kind: "cancelled", title: "✕ Cancelled", line: `by you · ${shortDate(at)}${kept}` };
  }
  const when = `${shortDate(at)} ${timeOfDay(at)}`;
  if (!isMerged(detail)) {
    return { kind: "closed", title: "Closed", line: when };
  }
  const method = (ending?.event === "merged" && METHODS[ending.note ?? ""]) || "merged";
  const into = source?.branch ? ` into ${source.branch}` : "";
  return { kind: "merged", title: "✓ Merged", line: `${when} · ${method}${into} · worktree and branch removed` };
}

/** Agent time, cost, and findings ("9 findings" / "all decided") when there are some. */
export function closedFigures({ sessions, findings }: TaskDetail): readonly ClosedFigure[] {
  const total = phaseUsage(sessions).at(-1);
  return [
    { value: lasted(total?.seconds ?? 0), label: "agent time" },
    { value: `${dollars(total?.costUsd ?? 0)}${total && total.withoutCost > 0 ? "+" : ""}`, label: "cost" },
    ...(findings.length > 0 ? [{ value: count(findings.length, "finding"), label: "all decided" }] : []),
  ];
}
