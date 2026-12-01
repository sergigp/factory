import type { Task, WaitsOn } from "../api/board";

/** "ready-to-build" → "Ready to build". */
export function phaseLabel(phase: string): string {
  const words = phase.replace(/-/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export const waitsOnLabel: Record<WaitsOn, string> = {
  human: "Needs you",
  agent: "Agent working",
  nobody: "",
};

/** Why a task that waits on the human is waiting, in one line. */
export function waitingReason(task: Task): string {
  if (task.blocked) {
    return task.blocked;
  }
  if (task.phase === "backlog") {
    return "In the backlog, not started";
  }
  return "Plan ready to review";
}
