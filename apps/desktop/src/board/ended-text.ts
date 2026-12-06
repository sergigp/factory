import type { Task } from "../api/factory";
import { pullRequestNumber } from "./needs-you";

/** "✓ merged · PR #41", "✓ closed", "✕ cancelled". */
export function endedText(task: Task): string {
  if (task.phase === "cancelled") {
    return "✕ cancelled";
  }
  const number = pullRequestNumber(task.pull_request_url);
  return number === undefined ? "✓ closed" : `✓ merged · PR #${number}`;
}
