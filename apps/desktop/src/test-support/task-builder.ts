import type { Task } from "../api/factory";

/** A task of the backlog, waiting on the human; `overrides` say what differs. */
export function aTask(overrides: Partial<Task> = {}): Task {
  return {
    slug: "a-task",
    number: null,
    title: null,
    title_pending: false,
    description: "A task.",
    phase: "backlog",
    blocked: null,
    failed_gates: 0,
    failed_checks: null,
    problem: null,
    pull_request_url: null,
    worktree: null,
    branch: null,
    plan: null,
    waits_on: "human",
    agent_running: false,
    agent_started_at: null,
    phase_clock: null,
    round_cap: null,
    open_questions: 0,
    findings_awaiting_decision: 0,
    plan_progress: null,
    updated_at: "2026-12-04T11:00:00.000Z",
    ...overrides,
  };
}
