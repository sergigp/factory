import type { ArchiveOutcome, Task } from "../api/factory";
import { timeOfDay } from "../app/time";
import { outcomeText } from "../archive/archive-groups";

export type DoneOutcome = Extract<ArchiveOutcome, "merged" | "cancelled">;

/** How a task done today ended; undefined for a closed one whose pull request was not merged. */
export function doneOutcome(task: Task): DoneOutcome | undefined {
  if (task.phase === "cancelled") {
    return "cancelled";
  }
  return task.pull_request_status?.state === "merged" ? "merged" : undefined;
}

/** "✓ Merged at 16:30", "✕ Cancelled at 16:30" or "Closed at 16:30", with the outcome it shows. */
export function doneText(task: Task): { outcome: DoneOutcome | undefined; text: string } {
  const outcome = doneOutcome(task);
  const ended = outcome === undefined ? "Closed" : outcomeText(outcome);
  return { outcome, text: `${ended} at ${timeOfDay(task.updated_at)}` };
}
