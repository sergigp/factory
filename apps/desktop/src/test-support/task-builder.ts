import type { Task } from "../api/factory";

/** A task of the backlog, waiting on the human; `overrides` say what differs. */
export function aTask(overrides: Partial<Task> = {}): Task {
  return {
    slug: "a-task",
    title_pending: false,
    description: "A task.",
    auto_build: false,
    phase: "backlog",
    failed_gates: 0,
    waits_on: "human",
    agent_running: false,
    open_questions: 0,
    findings_awaiting_decision: 0,
    updated_at: "2026-12-04T11:00:00.000Z",
    ...overrides,
  };
}
