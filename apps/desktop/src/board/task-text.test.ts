import { expect, it } from "vitest";
import type { Task } from "../api/factory";
import { isWaitingOnYou, needOf, statusOf } from "./task-text";

it("should ask for answers if a blocked task has open questions", () => {
  const blocked = task({ phase: "planning", blocked: "the planner has questions", open_questions: 3 });

  expect([needOf(blocked), statusOf(blocked), isWaitingOnYou(blocked)]).toEqual([
    "questions",
    { text: "Waiting on you: 3 questions", tone: "human" },
    true,
  ]);
});

it("should ask for decisions if a blocked task has findings to decide", () => {
  const blocked = task({ phase: "verification", blocked: "1 finding needs a decision", findings_awaiting_decision: 1 });

  expect([needOf(blocked), statusOf(blocked)]).toEqual([
    "findings",
    { text: "Waiting on you: 1 finding to decide", tone: "human" },
  ]);
});

it("should show the reason if a task is blocked on nothing it can list", () => {
  const blocked = task({ phase: "building", blocked: "building failed its checks 3 times" });

  expect([needOf(blocked), statusOf(blocked)]).toEqual([
    "blocked",
    { text: "Waiting on you: building failed its checks 3 times", tone: "human" },
  ]);
});

it("should ask for a verdict if the plan is ready", () => {
  expect([needOf(task({ phase: "ready-to-build" })), isWaitingOnYou(task({ phase: "ready-to-build" }))]).toEqual(["plan", true]);
});

it("should keep the backlog out of what waits on the human", () => {
  expect([needOf(task({ phase: "backlog" })), isWaitingOnYou(task({ phase: "backlog" }))]).toEqual(["start", false]);
});

it("should tell a running agent from one that was never started", () => {
  const running = task({ phase: "building", agent_running: true });
  const parked = task({ phase: "building" });

  expect([statusOf(running), isWaitingOnYou(running), needOf(parked), isWaitingOnYou(parked)]).toEqual([
    { text: "Agent is building", tone: "agent" },
    false,
    "agent-idle",
    true,
  ]);
});

it("should ask to merge if the task is published", () => {
  expect(needOf(task({ phase: "published" }))).toEqual("merge");
});

it("should need nothing if the task is closed or cancelled", () => {
  expect([needOf(task({ phase: "closed" })), needOf(task({ phase: "cancelled", blocked: "old reason" }))]).toEqual(["nothing", "nothing"]);
});

function task(overrides: Partial<Task>): Task {
  return {
    slug: "a-task",
    description: "A task.",
    phase: "backlog",
    blocked: null,
    failed_gates: 0,
    failed_checks: null,
    pull_request_url: null,
    worktree: null,
    branch: null,
    plan: null,
    waits_on: "human",
    agent_running: false,
    open_questions: 0,
    findings_awaiting_decision: 0,
    updated_at: "2026-12-01T12:00:00.000Z",
    ...overrides,
  };
}
