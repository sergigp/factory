import type { ArchiveOutcome, Task } from "../api/factory";

export type DoneOutcome = Extract<ArchiveOutcome, "merged" | "cancelled">;

/** How a task done today ended; undefined for a closed one whose pull request was not merged. */
export function doneOutcome(task: Task): DoneOutcome | undefined {
  return undefined;
}

/** Whether the task's pull request was merged. */
export function wasMerged(task: Task): boolean {
  return task.pull_request_status?.state === "merged";
}
