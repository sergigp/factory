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
      primary: { move: "answer", label: "Answer 5 questions" },
      secondary: undefined,
    },
    "a single question in building": {
      line: "1 question from the agent · waiting 1 m",
      failure: false,
      longWait: false,
      primary: { move: "answer", label: "Answer 1 question" },
      secondary: undefined,
    },
    findings: {
      line: "2 findings to decide · waiting 9 m",
      failure: false,
      longWait: false,
      primary: { move: "decide-findings", label: "Decide 2 findings" },
      secondary: undefined,
    },
    "plan gap": {
      line: "Sent back from Building: the plan must change · waiting 30 m",
      failure: false,
      longWait: false,
      primary: { move: "decide-plan-gap", label: "Decide" },
      secondary: undefined,
    },
    plan: {
      line: "The plan waits for your approval · waiting 1 h 30 m",
      failure: false,
      longWait: false,
      primary: { move: "build", label: "Build" },
      secondary: { move: "review-plan", label: "Review plan" },
    },
    failed: {
      line: "Agent stuck: building failed its checks 3 times · gave up 20 m ago",
      failure: true,
      longWait: false,
      primary: { move: "retry", label: "Retry" },
      secondary: { move: "see-what-failed", label: "See what failed" },
    },
    "failed without a check": {
      line: "Agent stuck: building stopped after 3 failed runs · gave up 10 m ago",
      failure: true,
      longWait: false,
      primary: { move: "retry", label: "Retry" },
      secondary: { move: "see-what-failed", label: "See what failed" },
    },
    approval: {
      line: "Pull request #42 waits for your approval · waiting 1 h 0 m",
      failure: false,
      longWait: false,
      primary: { move: "approve", label: "Approve and merge" },
      secondary: { move: "open-pull-request", label: "Open PR ↗" },
    },
    "approval without a link": {
      line: "Pull request waits for your approval · waiting 1 h 0 m",
      failure: false,
      longWait: false,
      primary: { move: "approve", label: "Approve and merge" },
      secondary: undefined,
    },
    idle: {
      line: "No agent is running: no playbook · waiting 3 m",
      failure: false,
      longWait: false,
      primary: { move: "start-agent", label: "Start agent" },
      secondary: undefined,
    },
    "idle in a project not ready": {
      line: "No agent starts until the project is ready · waiting 3 m",
      failure: false,
      longWait: false,
      primary: undefined,
      secondary: undefined,
    },
  });
});

it("should say why an agent is stuck", () => {
  const stuck = (phase: "building" | "verification", failed_gates: number, failed_checks: string | undefined) =>
    needsYouCard(aTask({ phase, blocked: `round cap reached in ${phase}; gate failed: lint`, failed_gates, failed_checks, updated_at: minutesAgo(20) }), READY, NOW).line;

  expect([stuck("building", 3, "lint"), stuck("verification", 2, undefined), stuck("building", 1, undefined), stuck("building", 0, undefined)]).toEqual([
    "Agent stuck: 3 failed builds (lint) · gave up 20 m ago",
    "Agent stuck: 2 failed rounds · gave up 20 m ago",
    "Agent stuck: 1 failed build · gave up 20 m ago",
    "Agent stuck: round cap reached in building; gate failed: lint · gave up 20 m ago",
  ]);
});

it("should show the blocked reason when the block is not the round cap", () => {
  const stuck = (blocked: string, failed_gates: number) =>
    needsYouCard(aTask({ phase: "building", blocked, failed_gates, failed_checks: "lint", updated_at: minutesAgo(20) }), READY, NOW).line;

  expect([stuck("need an API token", 1), stuck("the task's worktree is missing", 2)]).toEqual([
    "Agent stuck: need an API token · gave up 20 m ago",
    "Agent stuck: the task's worktree is missing · gave up 20 m ago",
  ]);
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
    pullRequestNumber(undefined),
  ]).toEqual(["42", "7", undefined, undefined]);
});
