import type { HistoryEntry, Phase, TaskDetail } from "../api/factory";
import { lasted, shortDate, timeOfDay } from "../app/time";
import { count } from "../board/count";
import { routeName } from "./route-text";
import { dollars, phaseUsage } from "./usage";

/** The moves to closed that follow a merge: the factory's, one outside it, or the human's. */
const MERGING_EVENTS = ["merged", "merged outside", "closed"];

export interface ClosedOutcome {
  readonly kind: "merged" | "closed" | "cancelled";
  /** "✓ Merged", "Closed", "✕ Cancelled". */
  readonly title: string;
  /** "7 Dec 16:30", "by you · 6 Dec · branch kept". */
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

export function closedOutcome(detail: TaskDetail): ClosedOutcome {
  const { task, history } = detail;
  const ending = endEntry(history, task.phase);
  const at = ending?.at ?? task.updated_at;
  if (task.phase === "cancelled") {
    const kept = task.kept_branch ? " · branch kept" : "";
    return { kind: "cancelled", title: "✕ Cancelled", line: `by you · ${shortDate(at)}${kept}` };
  }
  const when = `${shortDate(at)} ${timeOfDay(at)}`;
  return isMerged(detail) ? { kind: "merged", title: "✓ Merged", line: when } : { kind: "closed", title: "Closed", line: when };
}

/** Agent time, cost, the route ("Merges alone"), and findings ("9 findings" / "all decided"), each when there is one. */
export function closedFigures({ task, sessions, findings }: TaskDetail): readonly ClosedFigure[] {
  const total = phaseUsage(sessions).at(-1);
  return [
    { value: lasted(total?.seconds ?? 0), label: "agent time" },
    { value: `${dollars(total?.costUsd ?? 0)}${total && total.withoutCost > 0 ? "+" : ""}`, label: "cost" },
    ...(task.route ? [{ value: routeName(task.route.kind), label: task.route.set_by_person ? "route, set by you" : "route" }] : []),
    ...(findings.length > 0 ? [{ value: count(findings.length, "finding"), label: "all decided" }] : []),
  ];
}
