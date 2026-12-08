import type { Readiness, Task } from "../api/factory";
import type { QueueEntry } from "./queue-entry";

/** What a task is waiting for, which decides what the app offers on it. */
export type Need =
  | "start"
  | "questions"
  | "findings"
  | "plan-gap"
  | "blocked"
  | "plan"
  | "agent"
  | "not-ready"
  | "agent-idle"
  | "review"
  | "approve"
  | "merging"
  | "queued"
  | "paused"
  | "limited"
  | "nothing";

export type Tone = "human" | "agent" | "neutral";

const MOVE_TONES: Record<Need, Tone> = {
  start: "human",
  questions: "human",
  findings: "human",
  "plan-gap": "human",
  blocked: "human",
  plan: "human",
  agent: "agent",
  "not-ready": "human",
  "agent-idle": "human",
  review: "neutral",
  approve: "human",
  merging: "neutral",
  queued: "neutral",
  paused: "neutral",
  limited: "neutral",
  nothing: "neutral",
};

export function needOf(
  task: Task,
  readiness: Readiness,
  queued?: QueueEntry,
): Need {
  // A phase the app does not know: no move is offered on it.
  if (task.phase === "closed" || task.phase === "cancelled" || task.phase === "unknown") {
    return "nothing";
  }
  if (task.blocked !== undefined) {
    return task.open_questions > 0
      ? "questions"
      : task.findings_awaiting_decision > 0
        ? "findings"
        : task.plan_gap
          ? "plan-gap"
          : "blocked";
  }
  if (task.phase === "backlog") {
    return "start";
  }
  if (task.phase === "ready-to-build") {
    return "plan";
  }
  if (task.phase === "review") {
    return task.waiting_for === "approval" ? "approve" : "review";
  }
  if (task.phase === "merging") {
    return "merging";
  }
  if (task.agent_running) {
    return "agent";
  }
  if (!readiness.ready) {
    return "not-ready";
  }
  if (!queued || queued.problem !== undefined) {
    return "agent-idle";
  }
  if (queued.paused) {
    return "paused";
  }
  return queued.usage_limit_resets_at !== undefined ? "limited" : "queued";
}

/** The tone of the side's box: "human" when the move is the human's
 * (start, plan, blocked, questions, findings, not-ready, agent-idle, merge),
 * "agent" for an agent at work, "neutral" otherwise (queued, paused, limited, nothing). */
export function moveTone(need: Need): Tone {
  return MOVE_TONES[need];
}
