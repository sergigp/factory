import type { Task } from "../api/factory";
import { pullRequestNumber } from "./needs-you";

/** "✓ merged · PR #41", "✓ closed · PR #41", "✓ closed", "✕ cancelled". */
export function endedText(task: Task): string {
  if (task.phase === "cancelled") {
    return "✕ cancelled";
  }
  const number = pullRequestNumber(task.pull_request_url);
  if (number === undefined) {
    return "✓ closed";
  }
  return `✓ ${wasMerged(task) ? "merged" : "closed"} · PR #${number}`;
}

/** Whether the task's pull request was merged. */
export function wasMerged(task: Task): boolean {
  return task.pull_request_status?.state === "merged";
}
