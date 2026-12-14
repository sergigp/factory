import { expect, it } from "vitest";
import type { Task } from "../api/factory";
import { waitingNotification } from "./waiting-notification";

it("should say a plan waits to be judged", () => {
  expect(waitingNotification("todo-cli", "add-tags", waiting({ phase: "ready-to-build" }))).toEqual({
    title: "todo-cli: add-tags",
    body: "The plan is ready for you to judge.",
  });
});

it("should say how many questions wait for an answer", () => {
  const asked = waiting({ phase: "planning", blocked: "2 question(s)", open_questions: 2 });

  expect(waitingNotification("todo-cli", "add-tags", asked)).toEqual({
    title: "todo-cli: add-tags",
    body: "2 questions for you in Planning.",
  });
});

it("should say one question waits for an answer", () => {
  const asked = waiting({ phase: "building", blocked: "which format?", open_questions: 1 });

  expect(waitingNotification("todo-cli", "add-tags", asked)).toEqual({ title: "todo-cli: add-tags", body: "1 question for you in Building." });
});

it("should say how many findings wait for a decision", () => {
  const found = waiting({ phase: "verification", blocked: "1 finding needs a decision", findings_awaiting_decision: 1 });

  expect(waitingNotification("todo-cli", "add-tags", found)).toEqual({ title: "todo-cli: add-tags", body: "1 finding to decide in Verification." });
});

it("should say a round cap was reached and on what", () => {
  const capped = waiting({ phase: "publishing", blocked: "round cap reached in publishing; gate failed: ci green" });

  expect(waitingNotification("todo-cli", "add-tags", capped)).toEqual({ title: "todo-cli: add-tags", body: "Round cap reached in Publishing: gate failed: ci green" });
});

it("should say the plan has a gap and which", () => {
  const gap = waiting({ phase: "planning", blocked: "plan gap: the plan names no storage" });

  expect(waitingNotification("todo-cli", "add-tags", gap)).toEqual({ title: "todo-cli: add-tags", body: "The plan has a gap: the plan names no storage" });
});

it("should say the plan has a gap if the agent did not say which", () => {
  expect(waitingNotification("todo-cli", "add-tags", waiting({ phase: "planning", blocked: "plan gap" }))).toEqual({ title: "todo-cli: add-tags", body: "The plan has a gap." });
});

it("should give the agent's reason if it stopped for another one", () => {
  const stopped = waiting({ phase: "building", blocked: "the repository has no test command" });

  expect(waitingNotification("todo-cli", "add-tags", stopped)).toEqual({ title: "todo-cli: add-tags", body: "Stopped in Building: the repository has no test command" });
});

it("should say a task in the backlog waits to be started", () => {
  expect(waitingNotification("todo-cli", "add-tags", waiting({ phase: "backlog" }))).toEqual({ title: "todo-cli: add-tags", body: "Not started: it waits for you to start planning." });
});

it("should only say the task waits if nothing says why", () => {
  expect(waitingNotification("todo-cli", "add-tags", waiting({ phase: "review" }))).toEqual({ title: "todo-cli: add-tags", body: "Waiting on you." });
});

it("should only say the task waits if the task could not be read", () => {
  expect(waitingNotification("todo-cli", "add-tags", undefined)).toEqual({ title: "todo-cli: add-tags", body: "Waiting on you." });
});

function waiting(changes: Partial<Task>): Task {
  return {
    slug: "add-tags",
    number: undefined,
    title: undefined,
    description: "Add tags",
    auto_build: false,
    phase: "planning",
    blocked: undefined,
    failed_gates: 0,
    failed_checks: undefined,
    problem: undefined,
    pull_request_url: undefined,
    worktree: undefined,
    branch: undefined,
    plan: undefined,
    waits_on: "human",
    agent_running: false,
    agent_started_at: undefined,
    phase_clock: undefined,
    round_cap: undefined,
    open_questions: 0,
    findings_awaiting_decision: 0,
    plan_progress: undefined,
    updated_at: "2026-12-01T10:00:00+00:00",
    ...changes,
  };
}
