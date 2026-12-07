import type { ArchiveOutcome, Task } from "../api/factory";

export type DoneOutcome = Extract<ArchiveOutcome, "merged" | "cancelled">;

/** How a task done today ended; undefined for a closed one whose pull request was not merged. */
export function doneOutcome(task: Task): DoneOutcome | undefined {
  if (task.phase === "cancelled") {
    return "cancelled";
  }
  return task.pull_request_status?.state === "merged" ? "merged" : undefined;
}
