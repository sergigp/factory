import type { Task } from "../api/factory";

/** Whether the task's pull request was merged. */
export function wasMerged(task: Task): boolean {
  return task.pull_request_status?.state === "merged";
}
