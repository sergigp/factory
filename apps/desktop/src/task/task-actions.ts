import type { Task } from "../api/factory";

export type TaskAction = "open-in-vs-code" | "cancel" | "delete";

/** The Actions of a task, in order; none for a closed, cancelled, archived or unknown-phase task. */
export function taskActions(_task: Task): readonly TaskAction[] {
  return [];
}
