import type { Task } from "../api/factory";

/** "merged" beside the pull request of a closed task whose pull request was merged; nothing otherwise. */
export function endedText(task: Task): string | undefined {
  return task.phase === "closed" && wasMerged(task) ? "merged" : undefined;
}

/** Whether the task's pull request was merged. */
export function wasMerged(task: Task): boolean {
  return task.pull_request_status?.state === "merged";
}
