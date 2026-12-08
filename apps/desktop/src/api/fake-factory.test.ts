import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { needOf, type Need } from "../board/task-text";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { aTask } from "../test-support/task-builder";
import { createFakeFactory, type FakeFactoryOptions } from "./fake-factory";
import { Refusal, type Factory, type Task } from "./factory";
import { seedProjects } from "./fake-seed";

const NOW = new Date("2026-12-01T12:00:00.000Z");
const A_PHASE = 6200;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it("should hold only the board it is given", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW) });

  const board = await settled(factory.board());

  expect(board).toEqual([
    {
      name: "todo-cli",
      repository: "~/dev/personal/todo-cli",
      readiness: { ready: true, missing: [] },
      tasks: [{ ...aTask({ slug: "pin-todos" }), plan_gap: null, current_log: null, archived: false, cost_usd: 0 }],
      error: null,
    },
  ]);
});

it("should answer the readiness, comments and scheduler it is given", async () => {
  const notReady = { ready: false, missing: ["no playbook declared for planning"] };
  const said = [{ id: "C1", kind: "conversation" as const, author: "alex", bot: false, body: "Looks good.", created_at: NOW.toISOString() }];
  const scheduler = { max_agents: 1, running: [], queue: [], usage_limit_resets_at: null };
  const factory = createFakeFactory({
    projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })], { readiness: notReady, comments: { "pin-todos": said } })],
    clock: fakeClock(NOW),
    scheduler,
  });

  const answers = await settled(Promise.all([factory.board(), factory.comments("todo-cli", "pin-todos"), factory.scheduler()]));

  expect([answers[0][0]?.readiness, answers[1], answers[2]]).toEqual([notReady, said, scheduler]);
});

it("should fail a verb it is told to fail until it is allowed", async () => {
  const refusal = new Refusal("project 'todo-cli' is paused");
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW), failing: { plan: refusal } });

  const refused = await failure(factory.plan("todo-cli", "pin-todos"));
  factory.allow("plan");
  await settled(factory.plan("todo-cli", "pin-todos"));

  expect([refused, (await find(factory, "pin-todos", "todo-cli")).phase]).toEqual([refusal, "planning"]);
});

it("should log the writes it is asked for, in order, refused or not", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW), failing: { edit: new Refusal("locked") } });

  await settled(factory.board());
  await failure(factory.edit("todo-cli", "pin-todos", "Pin it"));
  await settled(factory.add("todo-cli", "Unpin a todo", null));
  await settled(factory.plan("todo-cli", "pin-todos"));

  expect(factory.calls()).toEqual([
    { verb: "edit", args: ["todo-cli", "pin-todos", "Pin it"] },
    { verb: "add", args: ["todo-cli", "Unpin a todo", null] },
    { verb: "plan", args: ["todo-cli", "pin-todos"] },
  ]);
});

it("should log the reads of the verbs asked for", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW) });

  await settled(factory.board());
  await settled(factory.archive("todo-cli", { sort: "cost" }));
  await settled(factory.plan("todo-cli", "pin-todos"));
  await settled(factory.board());

  expect(factory.calls("board", "archive")).toEqual([
    { verb: "board", args: [] },
    { verb: "archive", args: ["todo-cli", { sort: "cost" }] },
    { verb: "board", args: [] },
  ]);
});

it("should hold the answers of a verb until they are released", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW) });
  const answered: string[] = [];
  factory.hold("plan");

  const planned = factory.plan("todo-cli", "pin-todos").then(() => answered.push("plan"));
  await settled(factory.board());
  const before = [...answered];
  factory.release("plan");
  await settled(planned);

  expect([before, answered, (await find(factory, "pin-todos", "todo-cli")).phase]).toEqual([[], ["plan"], "planning"]);
});

it("should date what happens by its clock", async () => {
  const clock = fakeClock(NOW);
  const factory = createFakeFactory({ projects: [aFakeProject()], clock });

  const added = await settled(factory.add("todo-cli", "Pin a todo", null));
  clock.set(new Date("2026-12-01T13:00:00.000Z"));
  await settled(factory.edit("todo-cli", "pin-todo", "Pin a todo to the top"));

  expect([added.updated_at, (await find(factory, "pin-todo", "todo-cli")).updated_at]).toEqual(["2026-12-01T12:00:00.000Z", "2026-12-01T13:00:00.000Z"]);
});

it("should leave an agent at work until told to finish it, without an agent delay", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW) });
  const seen: string[] = [];
  const look = async () => seen.push(summary(await find(factory, "pin-todos", "todo-cli")));

  await settled(factory.plan("todo-cli", "pin-todos"));
  await vi.advanceTimersByTimeAsync(60_000);
  await look();
  factory.finishAgent("todo-cli", "pin-todos");
  await look();

  expect(seen).toEqual(["planning agent", "planning blocked questions=2"]);
});

it("should close a task once told its pull request is merged, without a merge delay", async () => {
  const review = aFakeTask({ slug: "pin-todos", phase: "review", pull_request_url: "https://github.com/o/r/pull/1" });
  const factory = createFakeFactory({ projects: [aFakeProject([review])], clock: fakeClock(NOW) });

  const refused = await failure(factory.close("todo-cli", "pin-todos"));
  factory.mergePullRequest("todo-cli", "pin-todos");
  await settled(factory.close("todo-cli", "pin-todos"));

  expect([refused.code, (await settled(factory.task("todo-cli", "pin-todos"))).task.phase]).toEqual(["pull-request-not-merged", "closed"]);
});

it("should post an approval on the pull request and move the task on at its next check", async () => {
  const review = aFakeTask({ slug: "pin-todos", phase: "review", waiting_for: "approval", pull_request_url: "https://github.com/o/r/pull/1" });
  const factory = createFakeFactory({ projects: [aFakeProject([review])], clock: fakeClock(NOW) });

  const answered = await settled(factory.approve("todo-cli", "pin-todos"));
  const before = await settled(factory.task("todo-cli", "pin-todos"));
  factory.checkPullRequest("todo-cli", "pin-todos");
  const after = await settled(factory.task("todo-cli", "pin-todos"));

  expect({
    answered: answered.waits_on,
    before: before.task.waits_on,
    comments: await settled(factory.comments("todo-cli", "pin-todos")),
    after: [after.task.waits_on, after.task.waiting_for, after.history.at(-1)?.event],
  }).toEqual({
    answered: "human",
    before: "human",
    comments: [{ id: "C1", kind: "conversation", author: "you", bot: false, body: "/approve", created_at: NOW.toISOString() }],
    after: ["pull-request", undefined, "approved"],
  });
});

it("should fail to approve a task that is not in review", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock: fakeClock(NOW) });

  const refused = await failure(factory.approve("todo-cli", "pin-todos"));

  expect([refused.message, await settled(factory.comments("todo-cli", "pin-todos"))]).toEqual(["cannot approve a task in backlog", []]);
});

it("should take a new task to an open pull request, stopping for the human on the way", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  const seen: string[] = [];
  const look = async () => seen.push(summary(await find(factory, "add-tags")));

  await settled(factory.add("dotfiles", "Add tags", null));
  await settled(factory.plan("dotfiles", "add-tags"));
  await look();
  await vi.advanceTimersByTimeAsync(A_PHASE);
  await look();
  await settled(factory.answer("dotfiles", "add-tags", { questions: { Q1: "b" }, findings: {}, comment: "" }));
  await vi.advanceTimersByTimeAsync(A_PHASE);
  await look();
  await settled(factory.build("dotfiles", "add-tags"));
  await vi.advanceTimersByTimeAsync(2 * A_PHASE);
  await look();
  await settled(factory.answer("dotfiles", "add-tags", { questions: {}, findings: { F2: "fix" }, comment: "" }));
  await vi.advanceTimersByTimeAsync(2 * A_PHASE);
  await look();

  expect(seen).toEqual([
    "planning agent",
    "planning blocked questions=2",
    "ready-to-build",
    "verification blocked findings=1",
    "review",
  ]);
});

it("should fail to close if the pull request is not merged", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const refused = await failure(factory.close("todo-cli", "sort-by-created-date"));

  expect(refused).toEqual(
    new Refusal(
      "the pull request of 'sort-by-created-date' is not merged; merge it first, or drop the task with `factory cancel sort-by-created-date`",
      "pull-request-not-merged",
    ),
  );
});

it("should fail to cancel if uncommitted work would be lost", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const refused = await failure(factory.cancel("todo-cli", "shell-completions", false));

  expect([refused.message, refused.code]).toEqual([
    "the task's worktree has 2 uncommitted file(s) that would be lost; commit them or pass --force",
    "work-would-be-lost",
  ]);
});

it("should cancel and discard the work if told to", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  await settled(factory.cancel("todo-cli", "shell-completions", true));

  expect(summary(await find(factory, "shell-completions", "todo-cli"))).toEqual("cancelled");
});

it("should keep a task blocked while a finding still waits for a decision", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix" }, comment: "" }));

  expect(summary(await find(factory, "priority-levels", "todo-cli"))).toEqual("verification blocked findings=1");
});

it("should send a task back to planning if a finding says the plan must change", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" }));

  expect(summary(await find(factory, "priority-levels", "todo-cli"))).toEqual("planning blocked");
});

it("should fail to add if the name is taken", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const refused = await failure(factory.add("todo-cli", "Anything", "add-due-dates"));

  expect(refused).toEqual(new Refusal("task 'add-due-dates' already exists", "already-exists"));
});

it("should follow a fake log line by line, then end", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  const heard: string[] = [];
  factory.followLog("todo-cli", "shell-completions", "20261201T115800Z-building.jsonl", {
    line: (text) => heard.push((JSON.parse(text) as { type: string }).type),
    end: () => heard.push("end"),
    fail: (message) => heard.push(`fail ${message}`),
  });

  await vi.advanceTimersByTimeAsync(0);
  expect(heard).toEqual(["system"]);

  await vi.advanceTimersByTimeAsync(1000);
  expect(heard).toEqual(["system", "assistant", "user", "assistant", "user", "assistant", "result", "end"]);
});

it("should follow only the last lines of a fake log if told a tail", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  const heard: string[] = [];
  factory.followLog(
    "todo-cli",
    "shell-completions",
    "20261201T115800Z-building.jsonl",
    {
      line: (text) => heard.push((JSON.parse(text) as { type: string }).type),
      end: () => heard.push("end"),
      fail: (message) => heard.push(`fail ${message}`),
    },
    2,
  );

  await vi.advanceTimersByTimeAsync(1000);

  expect(heard).toEqual(["assistant", "result", "end"]);
});

it("should give a running fake task its current log", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  const log = async () => (await find(factory, "archive-done-todos", "todo-cli")).current_log;

  const before = await log();
  void factory.plan("todo-cli", "archive-done-todos");
  await vi.advanceTimersByTimeAsync(200);
  const working = await log();
  await vi.advanceTimersByTimeAsync(A_PHASE);
  const after = await log();

  expect([before, working, after]).toEqual([null, expect.stringMatching(/-planning\.jsonl$/), null]);
});

it("should list the fake activity of a project newest first", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const all = await settled(factory.activity("todo-cli"));
  const newest = all[0]!.entry.at;
  const older = await settled(factory.activity("todo-cli", { before: newest, limit: 2 }));

  expect([
    all.length > 2,
    all.map((each) => Date.parse(each.entry.at)).every((at, index, times) => index === 0 || (times[index - 1] ?? Infinity) >= at),
    new Set(all.map((each) => each.task)).size > 1,
    older.length,
    older.every((each) => Date.parse(each.entry.at) < Date.parse(newest)),
  ]).toEqual([true, true, true, 2, true]);
});

it("should end a followed log when its fake session finishes", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  const heard: string[] = [];
  factory.followLog("todo-cli", "export-list-as-json", "logs/20261201T114600-building.jsonl", {
    line: () => heard.push("line"),
    end: () => heard.push("end"),
    fail: (message) => heard.push(`fail ${message}`),
  });

  await vi.advanceTimersByTimeAsync(1000);
  expect(heard).toEqual(["line", "line", "line", "line", "line", "line"]);

  await vi.advanceTimersByTimeAsync(A_PHASE);
  expect(heard).toEqual(["line", "line", "line", "line", "line", "line", "end"]);
  expect(factory.following("todo-cli", "export-list-as-json", "logs/20261201T114600-building.jsonl")).toEqual(0);
});

it("should give a building task its progress from its task list", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const progress = await Promise.all(
    ["export-list-as-json", "priority-levels", "archive-done-todos"].map(async (slug) => (await find(factory, slug, "todo-cli")).plan_progress),
  );

  expect(progress).toEqual([{ done: 2, total: 5 }, null, null]);
});

it("should move a task in the queue", async () => {
  const factory = createFakeFactory(onTheSampleBoard());
  factory.setScheduler({
    max_agents: 2, running: [],
    queue: ["a-first", "b-second", "c-third"].map((task) => ({ project: "todo-cli", task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null })),
    usage_limit_resets_at: null,
  });

  await settled(factory.moveInQueue("todo-cli", "c-third", 1));

  expect((await settled(factory.scheduler())).queue.map((entry) => entry.task)).toEqual(["a-first", "c-third", "b-second"]);
});

it("should fail to move a task that is not in the queue", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const refused = await failure(factory.moveInQueue("todo-cli", "shell-completions", 0));

  expect(refused).toEqual(new Refusal("task 'shell-completions' of 'todo-cli' is not in the queue"));
});

it("should leave archived fake tasks out of the board", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const board = await settled(factory.board());

  const slugs = board.find((project) => project.name === "todo-cli")!.tasks.map((task) => task.slug);
  expect([slugs.includes("pin-todos"), slugs.includes("todo-reminders"), slugs.includes("add-done-command"), slugs.includes("remote-sync")]).toEqual([true, true, false, false]);
});

it("should list the fake archive newest first with counts", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const archive = await settled(factory.archive("todo-cli"));

  expect(archive.tasks.map((task) => [task.slug, task.outcome])).toEqual([
    ["export-to-markdown", "merged"],
    ["sync-with-calendar", "cancelled"],
    ["add-done-command", "merged"],
    ["remote-sync", "cancelled"],
    ["show-count-in-prompt", "merged"],
    ["fix-typo-help-text", "merged"],
    ["interactive-mode", "cancelled"],
    ["sort-by-priority", "merged"],
    ["web-dashboard", "cancelled"],
    ["shell-completions", "merged"],
    ["rewrite-in-go", "closed"],
    ["encrypted-storage", "cancelled"],
    ["first-release", "merged"],
  ]);
  expect([archive.counts, archive.more, archive.tasks[0]!.pull_request_url]).toEqual([
    { all: 13, merged: 7, closed: 1, cancelled: 5 },
    false,
    "https://github.com/sample/todo-cli/pull/38",
  ]);
  expect(archive.tasks.slice(0, 2).map((task) => [task.slug, task.cost_usd, task.agent_seconds])).toEqual([
    ["export-to-markdown", 20.2, 4920],
    ["sync-with-calendar", 6.3, 2400],
  ]);
});

it("should sort the fake archive by cost and agent time", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const expensive = await settled(factory.archive("todo-cli", { sort: "cost" }));
  const longest = await settled(factory.archive("todo-cli", { sort: "longest", limit: 4 }));

  expect([expensive.tasks.map((task) => task.slug), longest.tasks.map((task) => task.slug)]).toEqual([
    [
      "first-release",
      "rewrite-in-go",
      "sort-by-priority",
      "shell-completions",
      "export-to-markdown",
      "add-done-command",
      "interactive-mode",
      "sync-with-calendar",
      "show-count-in-prompt",
      "fix-typo-help-text",
      "remote-sync",
      "web-dashboard",
      "encrypted-storage",
    ],
    ["first-release", "sort-by-priority", "rewrite-in-go", "shell-completions"],
  ]);
});

it("should answer the fake archive stats", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const stats = await settled(factory.archiveStats("todo-cli"));

  expect(stats).toEqual({
    tasks_merged: 6,
    spent_usd: 105.8,
    median_agent_seconds: 1400,
    median_cost_usd: 5.6,
    cost_by_phase: { planning: 21.7, building: 65.4, verification: 13.3, publishing: 4.5, review: 0.9 },
  });
});

it("should search, filter and page the fake archive", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const found = await settled(factory.archive("todo-cli", { search: " SYNC " }));
  const cancelled = await settled(factory.archive("todo-cli", { outcome: "cancelled", limit: 2 }));
  const second = await settled(factory.archive("todo-cli", { outcome: "cancelled", offset: 2, limit: 2 }));

  expect([found.tasks.map((task) => task.slug), found.counts]).toEqual([
    ["remote-sync"],
    { all: 1, merged: 0, closed: 0, cancelled: 1 },
  ]);
  expect([cancelled.tasks.map((task) => task.slug), cancelled.more, cancelled.counts.all]).toEqual([["sync-with-calendar", "remote-sync"], true, 13]);
  expect([second.tasks.map((task) => task.slug), second.more]).toEqual([["interactive-mode", "web-dashboard"], true]);
});

it("should mark an archived fake task in its view", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const [archived, today] = await Promise.all([settled(factory.task("todo-cli", "remote-sync")), settled(factory.task("todo-cli", "pin-todos"))]);

  expect([archived.task.archived, today.task.archived]).toEqual([true, false]);
});

it("should remove an image of a fake backlog task", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  await settled(factory.detach("todo-cli", "share-a-list", "01-sketch.png"));
  const detail = await settled(factory.task("todo-cli", "share-a-list"));

  expect(detail.attachments.map((attachment) => attachment.name)).toEqual(["02-flow.png"]);
});

it("should refuse to remove an image of a fake task past the backlog", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const refused = factory.detach("todo-cli", "add-due-dates", "01-sketch.png").then(
    () => "removed",
    (error: Error) => error.message,
  );
  await vi.advanceTimersByTimeAsync(A_PHASE);

  expect(await refused).toEqual("cannot remove images from a task in ready-to-build");
});

it("should seed a task in each state of the task screen", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const [project] = await settled(factory.board());
  const needs = new Set(project!.tasks.map((task) => needOf(task, { ready: true, missing: [] })));

  expect(["questions", "findings", "plan-gap", "blocked", "plan", "approve", "agent", "start", "review"].filter((need) => !needs.has(need as Need))).toEqual([]);
});

it("should say a review waiting for approval waits on the human", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const review = await find(factory, "todo-templates", "todo-cli");

  expect([review.phase, review.waiting_for, review.waits_on]).toEqual(["review", "approval", "human"]);
});

it("should say a task in review or merging waits on its pull request", async () => {
  const factory = createFakeFactory(onTheSampleBoard());

  const [watched, merging] = [await find(factory, "sort-by-created-date", "todo-cli"), await find(factory, "todo-stats", "todo-cli")];

  expect([watched.phase, watched.waits_on, merging.phase, merging.waits_on]).toEqual(["review", "pull-request", "merging", "pull-request"]);
});

/** The sample board demo mode shows, as it stands at `NOW`, with agents
 * that finish a phase in 6 seconds and logs sent a line every 40 ms. */
function onTheSampleBoard(): FakeFactoryOptions {
  return { projects: seedProjects(NOW), clock: fakeClock(NOW), delays: { line: 40, agent: 6000 } };
}

async function settled<T>(work: Promise<T>): Promise<T> {
  await vi.advanceTimersByTimeAsync(200);
  return work;
}

async function failure(work: Promise<unknown>): Promise<Refusal> {
  const caught = work.then(
    () => new Refusal("it went through"),
    (error: Refusal) => error,
  );
  await vi.advanceTimersByTimeAsync(200);
  return caught;
}

async function find(factory: Factory, slug: string, project = "dotfiles"): Promise<Task> {
  const board = await settled(factory.board());
  const task = board.find((each) => each.name === project)?.tasks.find((each) => each.slug === slug);
  if (!task) {
    throw new Error(`no task ${slug}`);
  }
  return task;
}

function summary(task: Task): string {
  return [
    task.phase,
    task.agent_running ? "agent" : "",
    task.blocked ? "blocked" : "",
    task.open_questions ? `questions=${task.open_questions}` : "",
    task.findings_awaiting_decision ? `findings=${task.findings_awaiting_decision}` : "",
  ]
    .filter((part) => part !== "")
    .join(" ");
}
