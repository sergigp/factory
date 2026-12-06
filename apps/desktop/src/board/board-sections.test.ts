import { expect, it } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { boardCounts, boardSections, countsText, sectionOf, waitingElsewhere } from "./board-sections";

/** Midday, 4 December 2026, local time. */
const NOW = new Date(2026, 11, 4, 12, 0);
const EARLIER_TODAY = new Date(2026, 11, 4, 9, 30).toISOString();
const YESTERDAY = new Date(2026, 11, 3, 18, 0).toISOString();

const queueEntry = (project: string, task: string, extra: Partial<SchedulerStatus["queue"][number]> = {}) => ({
  project,
  task,
  waiting_since: EARLIER_TODAY,
  paused: false,
  problem: null,
  ...extra,
});
const scheduler = (queue: SchedulerStatus["queue"]): SchedulerStatus => ({ max_agents: 2, running: [], queue, usage_limit_resets_at: null });

it("should take only the tasks closed or cancelled today in done today", () => {
  const tasks = [
    aTask({ slug: "closed-today", phase: "closed", waits_on: "nobody", updated_at: EARLIER_TODAY }),
    aTask({ slug: "cancelled-today", phase: "cancelled", waits_on: "nobody", updated_at: EARLIER_TODAY }),
    aTask({ slug: "closed-yesterday", phase: "closed", waits_on: "nobody", updated_at: YESTERDAY }),
    aTask({ slug: "cancelled-yesterday", phase: "cancelled", waits_on: "nobody", updated_at: YESTERDAY }),
  ];

  expect(boardSections(tasks, "todo-cli", null, NOW).doneToday.map((task) => task.slug)).toEqual(["closed-today", "cancelled-today"]);
  expect(tasks.map((task) => sectionOf(task, false, NOW))).toEqual(["done-today", "done-today", undefined, undefined]);
});

it("should put a task whose agent runs in running whatever its phase", () => {
  const phases = ["planning", "building", "verification", "publishing", "revise"] as const;

  expect(phases.map((phase) => sectionOf(aTask({ phase, waits_on: "agent", agent_running: true }), false, NOW))).toEqual(Array(5).fill("running"));
});

it("should number queue rows by their place in the whole queue", () => {
  const tasks = [aTask({ slug: "first", phase: "building", waits_on: "agent" }), aTask({ slug: "second", phase: "planning", waits_on: "agent" })];
  const whole = scheduler([queueEntry("yarrtube", "other"), queueEntry("todo-cli", "second"), queueEntry("yarrtube", "another"), queueEntry("todo-cli", "first")]);

  const { queue } = boardSections(tasks, "todo-cli", whole, NOW);

  expect(queue.map((row) => [row.task.slug, row.position])).toEqual([
    ["second", 1],
    ["first", 3],
  ]);
});

it("should count the top bar from the sections", () => {
  const tasks = [
    aTask({ slug: "needs", phase: "planning", blocked: "the planner has questions" }),
    aTask({ slug: "approval", phase: "review", waiting_for: "approval" }),
    aTask({ slug: "working", phase: "building", waits_on: "agent", agent_running: true }),
    aTask({ slug: "revising", phase: "revise", waits_on: "agent", agent_running: true }),
    aTask({ slug: "checks", phase: "review", waits_on: "pull-request" }),
    aTask({ slug: "merging", phase: "merging", waits_on: "pull-request" }),
    aTask({ slug: "queued", phase: "building", waits_on: "agent" }),
    aTask({ slug: "backlog", phase: "backlog" }),
    aTask({ slug: "done", phase: "closed", waits_on: "nobody", updated_at: EARLIER_TODAY }),
  ];

  const counts = boardCounts(boardSections(tasks, "todo-cli", scheduler([queueEntry("todo-cli", "queued")]), NOW), tasks);

  expect(counts).toEqual({ needYou: 2, agentsRunning: 2, pullRequestsOpen: 4, queued: 1, doneToday: 1 });
  expect(countsText(counts)).toEqual(["2 need you", "2 agents running · 4 pull requests open · 1 queued · 1 done today"]);
  expect(countsText({ needYou: 0, agentsRunning: 1, pullRequestsOpen: 1, queued: 0, doneToday: 0 })).toEqual([
    "0 need you",
    "1 agent running · 1 pull request open · 0 queued · 0 done today",
  ]);
});

it("should put each task in the section that takes it", () => {
  const cases: [string, ReturnType<typeof aTask>, boolean, string | undefined][] = [
    ["backlog", aTask({ phase: "backlog" }), false, "not-started"],
    ["a blocked backlog-less task", aTask({ phase: "planning", blocked: "questions" }), false, "needs-you"],
    ["a plan to approve", aTask({ phase: "ready-to-build" }), false, "needs-you"],
    ["a review waiting for approval", aTask({ phase: "review", waits_on: "human" }), false, "needs-you"],
    ["a review the factory watches", aTask({ phase: "review", waits_on: "pull-request" }), false, "pull-requests"],
    ["merging", aTask({ phase: "merging", waits_on: "pull-request" }), false, "pull-requests"],
    ["queued", aTask({ phase: "building", waits_on: "agent" }), true, "queue"],
    ["agent's with no agent and no queue entry", aTask({ phase: "building", waits_on: "agent" }), false, "needs-you"],
    ["revise waiting for a slot", aTask({ phase: "revise", waits_on: "agent" }), true, "queue"],
    ["nobody's", aTask({ phase: "verification", waits_on: "nobody" }), false, undefined],
  ];

  expect(cases.map(([, task, queued]) => sectionOf(task, queued, NOW))).toEqual(cases.map(([, , , section]) => section));
});

it("should order running by the start of the agent and the others by the latest update", () => {
  const tasks = [
    aTask({ slug: "late", phase: "building", agent_running: true, agent_started_at: "2026-12-04T11:00:00Z" }),
    aTask({ slug: "early", phase: "planning", agent_running: true, agent_started_at: "2026-12-04T10:00:00Z" }),
    aTask({ slug: "unknown", phase: "planning", agent_running: true }),
    aTask({ slug: "old-idea", updated_at: "2026-12-01T10:00:00Z" }),
    aTask({ slug: "new-idea", updated_at: "2026-12-03T10:00:00Z" }),
  ];

  const sections = boardSections(tasks, "todo-cli", null, NOW);

  expect([sections.running.map((task) => task.slug), sections.notStarted.map((task) => task.slug)]).toEqual([
    ["early", "late", "unknown"],
    ["new-idea", "old-idea"],
  ]);
});

it("should name each other project with tasks waiting on the human", () => {
  const board = (name: string, tasks: ReturnType<typeof aTask>[]) => ({ name, repository: `~/${name}`, readiness: { ready: true, missing: [] }, tasks, error: null });
  const projects = [
    board("todo-cli", [aTask({ phase: "planning", blocked: "x" })]),
    board("yarrtube", [aTask({ slug: "a", phase: "planning", blocked: "x" }), aTask({ slug: "b", phase: "building", blocked: "y" })]),
    board("quiet", [aTask({ phase: "building", agent_running: true })]),
  ];

  expect(waitingElsewhere(projects, "todo-cli", null, NOW)).toEqual([{ name: "yarrtube", waiting: 2 }]);
});
