import type { PlanProgress, Task } from "../api/factory";

/** "plan task <min(done + 1, total)> of <total>" while building with plan progress, "round <failed_gates + 1>" otherwise. */
export function runningProgress(task: Task): string {
  const progress = buildProgress(task);
  if (progress) {
    return `plan task ${Math.min(progress.done + 1, progress.total)} of ${progress.total}`;
  }
  return `round ${task.failed_gates + 1}`;
}

/** The plan progress while building with a known one; undefined otherwise. */
export function buildProgress(task: Task): PlanProgress | undefined {
  return task.phase === "building" ? task.plan_progress : undefined;
}

/** "<done>/<total> tasks". */
export function buildProgressText(progress: PlanProgress): string {
  return `${progress.done}/${progress.total} tasks`;
}
