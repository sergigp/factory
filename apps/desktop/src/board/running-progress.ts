import type { Task } from "../api/factory";

/** "plan task <min(done + 1, total)> of <total>" while building with plan progress, "round <failed_gates + 1>" otherwise. */
export function runningProgress(task: Task): string {
  const progress = task.plan_progress;
  if (task.phase === "building" && progress) {
    return `plan task ${Math.min(progress.done + 1, progress.total)} of ${progress.total}`;
  }
  return `round ${task.failed_gates + 1}`;
}
