import { expect, it } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS } from "../test-support/fake-board";
import { aTask } from "../test-support/task-builder";
import { moveTone, type Need, needOf } from "./need";
import { queueEntry } from "./queue-entry";
import { statusOf } from "./task-status";
import { isWaitingOnYou, needWaitsOnYou } from "./waiting-on-you";

const NOW = new Date("2026-12-04T12:00:00Z");
/** When the usage limit resets: today at 19:30, local time. */
const RESETS_TODAY = new Date(2026, 11, 4, 19, 30).toISOString();

it("should ask for answers if a blocked task has open questions", () => {
  const blocked = aTask({
    phase: "planning",
    blocked: "the planner has questions",
    open_questions: 3,
  });

  expect([
    needOf(blocked, READY),
    statusOf(blocked, READY, NOW),
    isWaitingOnYou(blocked, undefined, "todo-cli"),
  ]).toEqual([
    "questions",
    { text: "Waiting on you: 3 questions", tone: "human" },
    true,
  ]);
});

it("should ask for decisions if a blocked task has findings to decide", () => {
  const blocked = aTask({
    phase: "verification",
    blocked: "1 finding needs a decision",
    findings_awaiting_decision: 1,
  });

  expect([needOf(blocked, READY), statusOf(blocked, READY, NOW)]).toEqual([
    "findings",
    { text: "Waiting on you: 1 finding to decide", tone: "human" },
  ]);
});

it("should ask for a decision if a plan gap blocks the task", () => {
  const gap = aTask({ phase: "planning", blocked: "plan gap: the plan never says how dates are stored", plan_gap: { from: "building", reason: "the plan never says how dates are stored" } });
  const older = aTask({ phase: "planning", blocked: "plan gap: the plan never says how dates are stored" });

  expect([needOf(gap, READY), needWaitsOnYou(needOf(gap, READY)), statusOf(gap, READY, NOW), needOf(older, READY)]).toEqual([
    "plan-gap",
    true,
    { text: "Waiting on you: decide how the plan changes", tone: "human" },
    "blocked",
  ]);
});

it("should show the reason if a task is blocked on nothing it can list", () => {
  const blocked = aTask({
    phase: "building",
    blocked: "building failed its checks 3 times",
  });

  expect([needOf(blocked, READY), statusOf(blocked, READY, NOW)]).toEqual([
    "blocked",
    {
      text: "Waiting on you: building failed its checks 3 times",
      tone: "human",
    },
  ]);
});

it("should ask for a verdict if the plan is ready", () => {
  expect([
    needOf(aTask({ phase: "ready-to-build" }), READY),
    isWaitingOnYou(aTask({ phase: "ready-to-build" }), undefined, "todo-cli"),
  ]).toEqual(["plan", true]);
});

it("should keep the backlog out of what waits on the human", () => {
  expect([
    needOf(aTask({ phase: "backlog" }), READY),
    isWaitingOnYou(aTask({ phase: "backlog" }), undefined, "todo-cli"),
  ]).toEqual(["start", false]);
});

it("should tell a running agent from one that was never started", () => {
  const running = aTask({ phase: "building", agent_running: true });
  const parked = aTask({ phase: "building" });

  expect([
    statusOf(running, READY, NOW),
    isWaitingOnYou(running, undefined, "todo-cli"),
    needOf(parked, READY),
    isWaitingOnYou(parked, undefined, "todo-cli"),
  ]).toEqual([
    { text: "Agent is building", tone: "agent" },
    false,
    "agent-idle",
    true,
  ]);
});

it("should tone the side's box by whose move it is", () => {
  const needs: Need[] = ["start", "plan", "blocked", "questions", "findings", "not-ready", "agent-idle", "review", "agent", "queued", "paused", "limited", "nothing"];

  expect(Object.fromEntries(needs.map((need) => [need, moveTone(need)]))).toEqual({
    start: "human",
    plan: "human",
    blocked: "human",
    questions: "human",
    findings: "human",
    "not-ready": "human",
    "agent-idle": "human",
    review: "neutral",
    agent: "agent",
    queued: "neutral",
    paused: "neutral",
    limited: "neutral",
    nothing: "neutral",
  });
});

it("should say a paused task waits for the scheduler while the usage limit holds", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: true, problem: undefined }],
    usage_limit_resets_at: RESETS_TODAY,
  };

  expect(needOf(aTask({ slug: "export-json", phase: "building" }), READY, queueEntry(status, "todo-cli", "export-json"))).toEqual("paused");
});

it("should need the project to be ready when an agent's move has no agent", () => {
  const parked = aTask({ phase: "planning" });

  expect([
    needOf(parked, WITHOUT_PLAYBOOKS),
    isWaitingOnYou(parked, undefined, "todo-cli"),
    needOf(parked, READY),
  ]).toEqual(["not-ready", true, "agent-idle"]);
});

it("should derive the needs of review, revise and merging tasks", () => {
  const tasks = [
    aTask({ phase: "review", waits_on: "pull-request", waiting_for: "checks" }),
    aTask({ phase: "review", waits_on: "human", waiting_for: "approval" }),
    aTask({ phase: "review", waits_on: "pull-request" }),
    aTask({ phase: "revise", waits_on: "agent", agent_running: true }),
    aTask({ phase: "merging", waits_on: "pull-request" }),
    aTask({ phase: "merging", waits_on: "human", blocked: "merge failed: Head branch was modified" }),
  ];

  expect(tasks.map((each) => [needOf(each, READY), needWaitsOnYou(needOf(each, READY))])).toEqual([
    ["review", false],
    ["approve", true],
    ["review", false],
    ["agent", false],
    ["merging", false],
    ["blocked", true],
  ]);
});

it("should need nothing if the task is closed or cancelled", () => {
  expect([
    needOf(aTask({ phase: "closed" }), READY),
    needOf(aTask({ phase: "cancelled", blocked: "old reason" }), READY),
  ]).toEqual(["nothing", "nothing"]);
});
