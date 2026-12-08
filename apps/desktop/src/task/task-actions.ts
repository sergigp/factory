import type { Task } from "../api/factory";

export type TaskAction = "open-in-vs-code" | "cancel" | "delete";

/** The Actions of a task, in order; none for a closed, cancelled, archived or unknown-phase task. */
export function taskActions(task: Task): readonly TaskAction[] {
  if (task.archived === true || task.phase === "unknown" || task.phase === "closed" || task.phase === "cancelled") {
    return [];
  }
  if (task.phase === "backlog") {
    return ["delete"];
  }
  return task.worktree ? ["open-in-vs-code", "cancel"] : ["cancel"];
}
