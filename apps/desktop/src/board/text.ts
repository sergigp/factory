import type { Task, WaitsOn } from "../api/board";

/** "ready-for-development" → "Ready for development". */
export function phaseLabel(phase: string): string {
  const words = phase.replace(/-/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export const waitsOnLabel: Record<WaitsOn, string> = {
  human: "Needs you",
  reviewer: "In review",
  agent: "Agent working",
  factory: "Waiting",
  nobody: "",
};

/** Why a task that waits on the human is waiting, in one line. */
export function waitingReason(task: Task): string {
  if (task.needs_human) {
    return task.needs_human;
  }
  if (task.phase === "backlog") {
    return "In the backlog, not started";
  }
  return "Plan ready to review";
}
