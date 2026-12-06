import { expect, it } from "vitest";
import type { Readiness } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { isLongWait, needsYouCard, pullRequestNumber } from "./needs-you";

const NOW = new Date("2026-12-04T12:00:00Z");
const READY: Readiness = { ready: true, missing: [] };
const NOT_READY: Readiness = { ready: false, missing: ["no playbook declared for building"] };
const minutesAgo = (minutes: number) => new Date(NOW.getTime() - minutes * 60_000).toISOString();

it("should say why and since when a task needs you, by need", () => {
  const cards = {
    questions: needsYouCard(aTask({ phase: "planning", blocked: "questions", open_questions: 5, updated_at: minutesAgo(5) }), READY, NOW),
    "a single question in building": needsYouCard(aTask({ phase: "building", blocked: "questions", open_questions: 1, updated_at: minutesAgo(1) }), READY, NOW),
    findings: needsYouCard(aTask({ phase: "verification", blocked: "findings", findings_awaiting_decision: 2, updated_at: minutesAgo(9) }), READY, NOW),
    "plan gap": needsYouCard(aTask({ phase: "planning", blocked: "plan gap", plan_gap: { from: "building", reason: "the task list lacks a migration" }, updated_at: minutesAgo(30) }), READY, NOW),
    plan: needsYouCard(aTask({ phase: "ready-to-build", updated_at: minutesAgo(90) }), READY, NOW),
    failed: needsYouCard(aTask({ phase: "building", blocked: "building failed its checks 3 times", failed_checks: "lint", updated_at: minutesAgo(20) }), READY, NOW),
    "failed without a check": needsYouCard(aTask({ phase: "building", blocked: "building stopped after 3 failed runs", updated_at: minutesAgo(10) }), READY, NOW),
    approval: needsYouCard(
      aTask({ phase: "review", waits_on: "human", waiting_for: "approval", pull_request_url: "https://github.com/o/r/pull/42", updated_at: minutesAgo(60) }),
      READY,
      NOW,
    ),
    "approval without a link": needsYouCard(aTask({ phase: "review", waits_on: "human", waiting_for: "approval", updated_at: minutesAgo(60) }), READY, NOW),
    idle: needsYouCard(aTask({ phase: "building", waits_on: "agent", problem: "no playbook", updated_at: minutesAgo(3) }), READY, NOW),
    "idle in a project not ready": needsYouCard(aTask({ phase: "building", waits_on: "agent", updated_at: minutesAgo(3) }), NOT_READY, NOW),
  };

  expect(cards).toEqual({
    questions: {
      line: "5 questions from the planner · waiting 5 m",
      failure: false,
      longWait: false,
      moves: [{ move: "answer", label: "Answer 5 questions" }],
    },
    "a single question in building": {
      line: "1 question from the agent · waiting 1 m",
      failure: false,
      longWait: false,
      moves: [{ move: "answer", label: "Answer 1 question" }],
    },
    findings: {
      line: "2 findings from verification · waiting 9 m",
      failure: false,
      longWait: false,
      moves: [{ move: "decide-findings", label: "Decide 2 findings" }],
    },
    "plan gap": {
      line: "Plan gap: the task list lacks a migration · waiting 30 m",
      failure: false,
      longWait: false,
      moves: [{ move: "decide-plan-gap", label: "Decide the plan gap" }],
    },
    plan: {
      line: "The plan is written and needs your approval · waiting 1 h",
      failure: false,
      longWait: false,
      moves: [
        { move: "build", label: "Build" },
        { move: "review-plan", label: "Review plan" },
      ],
    },
    failed: {
      line: "building failed its checks 3 times (failed check: lint) · gave up 20 min ago",
      failure: true,
      longWait: false,
      moves: [
        { move: "see-what-failed", label: "See what failed" },
        { move: "retry", label: "Retry" },
      ],
    },
    "failed without a check": {
      line: "building stopped after 3 failed runs · gave up 10 min ago",
      failure: true,
      longWait: false,
      moves: [
        { move: "see-what-failed", label: "See what failed" },
        { move: "retry", label: "Retry" },
      ],
    },
    approval: {
      line: "Pull request #42 waits for your approval · waiting 1 h",
      failure: false,
      longWait: false,
      moves: [
        { move: "approve", label: "Approve and merge" },
        { move: "open-pull-request", label: "Open PR #42 ↗" },
      ],
    },
    "approval without a link": {
      line: "Pull request waits for your approval · waiting 1 h",
      failure: false,
      longWait: false,
      moves: [{ move: "approve", label: "Approve and merge" }],
    },
    idle: {
      line: "Ready for building, no agent is running: no playbook · waiting 3 m",
      failure: true,
      longWait: false,
      moves: [{ move: "start-agent", label: "Start agent" }],
    },
    "idle in a project not ready": {
      line: "Ready for building, but the project is not ready · waiting 3 m",
      failure: false,
      longWait: false,
      moves: [],
    },
  });
});

it("should find a long wait by phase", () => {
  const waiting = (phase: "planning" | "ready-to-build" | "review" | "building", hours: number) =>
    isLongWait(aTask({ phase, updated_at: new Date(NOW.getTime() - hours * 3_600_000 - 60_000).toISOString() }), NOW);

  expect([waiting("planning", 3), waiting("planning", 4), waiting("ready-to-build", 23), waiting("ready-to-build", 24), waiting("review", 25), waiting("building", 7), waiting("building", 8)]).toEqual([
    false,
    true,
    false,
    true,
    true,
    false,
    true,
  ]);
});

it("should read a pull request number from its url", () => {
  expect([
    pullRequestNumber("https://github.com/sample/todo-cli/pull/42"),
    pullRequestNumber("https://github.com/sample/todo-cli/pull/7/files"),
    pullRequestNumber("https://github.com/sample/todo-cli"),
    pullRequestNumber(null),
  ]).toEqual(["42", "7", undefined, undefined]);
});
