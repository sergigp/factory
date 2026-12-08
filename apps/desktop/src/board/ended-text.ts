import type { ArchiveOutcome, ArchivedTask, Task } from "../api/factory";
import { endedDay, timeOfDay } from "../app/time";
import { outcomeText } from "../archive/archive-groups";

export type DoneOutcome = Extract<ArchiveOutcome, "merged" | "cancelled">;

/** How a recently done task ended; undefined for a closed one whose pull request was not merged. */
export function doneOutcome(task: Task): DoneOutcome | undefined {
  if (task.phase === "cancelled") {
    return "cancelled";
  }
  return task.pull_request_status?.state === "merged" ? "merged" : undefined;
}

/** "✓ Merged at 16:30" today, "✕ Cancelled yesterday at 16:30", "✕ PR closed on Dec 6th at 16:30";
 * "Closed …" when the outcome is not known. */
export function endedText(outcome: ArchivedTask["outcome"] | undefined, at: string, now: Date): string {
  const ended = outcome === undefined || outcome === "unknown" ? "Closed" : outcomeText(outcome);
  const day = endedDay(at, now);
  return `${ended}${day === "today" ? "" : ` ${day}`} at ${timeOfDay(at)}`;
}

/** How and when a task on the board ended, with the outcome it shows. */
export function doneText(task: Task, now: Date): { outcome: DoneOutcome | undefined; text: string } {
  const outcome = doneOutcome(task);
  return { outcome, text: endedText(outcome, task.updated_at, now) };
}
