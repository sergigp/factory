import { expect, it } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { boardSections, sectionOf, waitingElsewhere } from "./board-sections";

/** Midday, 4 December 2026, local time. */
const NOW = new Date(2026, 11, 4, 12, 0);
const EARLIER_TODAY = new Date(2026, 11, 4, 9, 30).toISOString();
const YESTERDAY = new Date(2026, 11, 3, 18, 0).toISOString();
const THREE_DAYS_AGO = new Date(2026, 11, 1, 23, 59).toISOString();
const SIX_DAYS_AGO_AT_MIDNIGHT = new Date(2026, 10, 28).toISOString();
const JUST_BEFORE_SIX_DAYS_AGO = new Date(2026, 10, 27, 23, 59).toISOString();

const queueEntry = (project: string, task: string, extra: Partial<SchedulerStatus["queue"][number]> = {}) => ({
  project,
  task,
  waiting_since: EARLIER_TODAY,
  paused: false,
  problem: undefined,
  ...extra,
});
const scheduler = (queue: SchedulerStatus["queue"]): SchedulerStatus => ({ max_agents: 2, running: [], queue, usage_limit_resets_at: undefined });

it("should take only the tasks closed or cancelled in the last seven days in done recently", () => {
  const tasks = [
    aTask({ slug: "closed-today", phase: "closed", waits_on: "nobody", updated_at: EARLIER_TODAY }),
    aTask({ slug: "cancelled-yesterday", phase: "cancelled", waits_on: "nobody", updated_at: YESTERDAY }),
    aTask({ slug: "closed-three-days-ago", phase: "closed", waits_on: "nobody", updated_at: THREE_DAYS_AGO }),
    aTask({ slug: "closed-six-days-ago", phase: "closed", waits_on: "nobody", updated_at: SIX_DAYS_AGO_AT_MIDNIGHT }),
    aTask({ slug: "cancelled-before", phase: "cancelled", waits_on: "nobody", updated_at: JUST_BEFORE_SIX_DAYS_AGO }),
  ];

  expect(boardSections(tasks, "todo-cli", undefined, NOW).doneRecently.map((task) => task.slug)).toEqual(["closed-today", "cancelled-yesterday", "closed-three-days-ago", "closed-six-days-ago"]);
  expect(tasks.map((task) => sectionOf(task, false, NOW))).toEqual(["done-recently", "done-recently", "done-recently", "done-recently", undefined]);
});

it("should put a task whose agent runs in running whatever its phase", () => {
  const phases = ["planning", "building", "verification", "publishing", "revise"] as const;

  expect(phases.map((phase) => sectionOf(aTask({ phase, waits_on: "agent", agent_running: true }), false, NOW))).toEqual(Array(5).fill("running"));
});

it("should put a task in a phase the app does not know in other, whatever it waits on", () => {
  const tasks = [
    aTask({ slug: "human", phase: "unknown", waits_on: "human", updated_at: "2026-12-04T08:00:00Z" }),
    aTask({ slug: "agent", phase: "unknown", waits_on: "agent", updated_at: "2026-12-04T09:00:00Z" }),
    aTask({ slug: "running", phase: "unknown", waits_on: "agent", agent_running: true, updated_at: "2026-12-04T10:00:00Z" }),
    aTask({ slug: "nobody", phase: "unknown", waits_on: "nobody", updated_at: "2026-12-04T11:00:00Z" }),
  ];
  const queued = scheduler(tasks.map((task) => queueEntry("todo-cli", task.slug)));

  expect([tasks.map((task) => sectionOf(task, true, NOW)), boardSections(tasks, "todo-cli", queued, NOW)]).toEqual([
    ["other", "other", "other", "other"],
    { needsYou: [], running: [], pullRequests: [], queue: [], notStarted: [], other: tasks.toReversed(), doneRecently: [] },
  ]);
});

it("should put a task that waits on what the app does not know with the others, unless its agent runs", () => {
  const tasks = [aTask({ phase: "building", waits_on: "unknown" }), aTask({ phase: "building", waits_on: "unknown", agent_running: true })];

  expect(tasks.map((task) => sectionOf(task, true, NOW))).toEqual(["other", "running"]);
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
    ["in a phase the app does not know", aTask({ phase: "unknown", waits_on: "human" }), false, "other"],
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

  const sections = boardSections(tasks, "todo-cli", undefined, NOW);

  expect([sections.running.map((task) => task.slug), sections.notStarted.map((task) => task.slug)]).toEqual([
    ["early", "late", "unknown"],
    ["new-idea", "old-idea"],
  ]);
});

it("should name each other project with tasks waiting on the human", () => {
  const board = (name: string, tasks: ReturnType<typeof aTask>[]) => ({ name, repository: `~/${name}`, readiness: { ready: true, missing: [] }, tasks, error: undefined });
  const projects = [
    board("todo-cli", [aTask({ phase: "planning", blocked: "x" })]),
    board("yarrtube", [aTask({ slug: "a", phase: "planning", blocked: "x" }), aTask({ slug: "b", phase: "building", blocked: "y" })]),
    board("quiet", [aTask({ phase: "building", agent_running: true })]),
  ];

  expect(waitingElsewhere(projects, "todo-cli", undefined, NOW)).toEqual([{ name: "yarrtube", waiting: 2 }]);
});
