import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { needOf, type Need } from "../board/need";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { anArchivedFakeTask, aPaidSession } from "../test-support/archived-fake-task-builder";
import { aFakeTask, aSession } from "../test-support/fake-task-builder";
import { aTask } from "../test-support/task-builder";
import { createFakeFactory, type FakeFactoryOptions } from "./fake-factory";
import { Refusal, type ArchivedTask, type Factory, type Finding, type HistoryEntry, type Phase, type Task } from "./factory";
import { seedProjects } from "./fake-seed";
import type { FakeTask } from "./fake-task";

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
      tasks: [{ ...aTask({ slug: "pin-todos" }), plan_gap: undefined, current_log: undefined, archived: false, comments_waiting: 0, cost_usd: 0 }],
      error: undefined,
    },
  ]);
});

it("should answer the readiness, comments and scheduler it is given", async () => {
  const notReady = { ready: false, missing: ["no playbook declared for planning"] };
  const said = [{ id: "C1", kind: "conversation" as const, author: "alex", bot: false, body: "Looks good.", created_at: NOW.toISOString() }];
  const scheduler = { max_agents: 1, running: [], queue: [], usage_limit_resets_at: undefined };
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
  await settled(factory.add("todo-cli", "Unpin a todo", undefined, false));
  await settled(factory.plan("todo-cli", "pin-todos"));

  expect(factory.calls()).toEqual([
    { verb: "edit", args: ["todo-cli", "pin-todos", "Pin it"] },
    { verb: "add", args: ["todo-cli", "Unpin a todo", undefined, false] },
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

it("should answer the calls held newest first when so released", async () => {
  const factory = createFakeFactory({ projects: [aFakeProject()], clock: fakeClock(NOW) });
  const answered: string[] = [];
  factory.hold("archive");

  const older = factory.archive("todo-cli", { sort: "newest" }).then(() => answered.push("older"));
  const newer = factory.archive("todo-cli", { sort: "cost" }).then(() => answered.push("newer"));
  await settled(factory.board());
  factory.release("archive", "newest-first");
  await settled(Promise.all([older, newer]));

  expect(answered).toEqual(["newer", "older"]);
});

it("should date what happens by its clock", async () => {
  const clock = fakeClock(NOW);
  const factory = createFakeFactory({ projects: [aFakeProject()], clock });

  const added = await settled(factory.add("todo-cli", "Pin a todo", undefined, false));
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
  const factory = createFakeFactory({ ...onABoardOf(), projects: [aFakeProject([], { name: "dotfiles", repository: "~/dotfiles" })] });
  const seen: string[] = [];
  const look = async () => seen.push(summary(await find(factory, "add-tags")));

  await settled(factory.add("dotfiles", "Add tags", undefined, false));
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

it("should build a planned task by itself if it builds by itself", async () => {
  const factory = createFakeFactory(onABoardOf());
  await settled(factory.add("todo-cli", "Add tags", undefined, true));
  await settled(factory.plan("todo-cli", "add-tags"));
  await vi.advanceTimersByTimeAsync(A_PHASE);
  await settled(factory.answer("todo-cli", "add-tags", { questions: { Q1: "b" }, findings: {}, comment: "" }));
  await vi.advanceTimersByTimeAsync(A_PHASE);

  const detail = await settled(factory.task("todo-cli", "add-tags"));

  const events = detail.history.map((entry) => `${entry.event} ${entry.to}`);
  expect([events.includes("auto build building"), events.includes("done ready-to-build"), detail.task.phase === "ready-to-build"]).toEqual([true, false, false]);
});

it("should fail to close if the pull request is not merged", async () => {
  const factory = createFakeFactory(onABoardOf(aFakeTask({ slug: "sort-by-created-date", phase: "review", pull_request_url: "https://github.com/o/r/pull/14" })));

  const refused = await failure(factory.close("todo-cli", "sort-by-created-date"));

  expect(refused).toEqual(
    new Refusal(
      "the pull request of 'sort-by-created-date' is not merged; merge it first, or drop the task with `factory cancel sort-by-created-date`",
      "pull-request-not-merged",
    ),
  );
});

it("should fail to cancel if uncommitted work would be lost", async () => {
  const factory = createFakeFactory(onABoardOf(withUncommittedWork(2)));

  const refused = await failure(factory.cancel("todo-cli", "shell-completions", false));

  expect([refused.message, refused.code]).toEqual([
    "the task's worktree has 2 uncommitted file(s) that would be lost; commit them or pass --force",
    "work-would-be-lost",
  ]);
});

it("should cancel and discard the work if told to", async () => {
  const factory = createFakeFactory(onABoardOf(withUncommittedWork(2)));

  await settled(factory.cancel("todo-cli", "shell-completions", true));

  expect(summary(await find(factory, "shell-completions", "todo-cli"))).toEqual("cancelled");
});

it("should keep a task blocked while a finding still waits for a decision", async () => {
  const factory = createFakeFactory(onABoardOf(withTwoFindingsToDecide()));

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix" }, comment: "" }));

  expect(summary(await find(factory, "priority-levels", "todo-cli"))).toEqual("verification blocked findings=1");
});

it("should send a task back to planning if a finding says the plan must change", async () => {
  const factory = createFakeFactory(onABoardOf(withTwoFindingsToDecide()));

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" }));

  expect(summary(await find(factory, "priority-levels", "todo-cli"))).toEqual("planning blocked");
});

it("should keep a task in verification and fix the plan if a finding is decided amend", async () => {
  const factory = createFakeFactory(onABoardOf(withTwoFindingsToDecide()));
  const look = async () => [summary(await find(factory, "priority-levels", "todo-cli")), (await settled(factory.task("todo-cli", "priority-levels"))).findings.map((each) => `${each.id}=${each.status}`)];

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "amend", F4: "leave" }, comment: "" }));
  const decided = await look();
  factory.finishAgent("todo-cli", "priority-levels");

  expect([decided, await look()]).toEqual([
    ["verification agent", ["F2=to-amend", "F4=left"]],
    ["publishing agent", ["F2=fixed", "F4=left"]],
  ]);
});

it("should stop the phase clock while the task is blocked and start it again on the answer", async () => {
  const clock = fakeClock(NOW);
  const factory = createFakeFactory({ projects: [aFakeProject([aFakeTask({ slug: "pin-todos" })])], clock });
  const clocks: Task["phase_clock"][] = [];
  const look = async () => clocks.push((await find(factory, "pin-todos", "todo-cli")).phase_clock);

  await settled(factory.plan("todo-cli", "pin-todos"));
  await look();
  clock.set(new Date("2026-12-01T12:05:00.000Z"));
  factory.finishAgent("todo-cli", "pin-todos");
  await look();
  clock.set(new Date("2026-12-01T13:00:00.000Z"));
  await settled(factory.answer("todo-cli", "pin-todos", { questions: {}, findings: {}, comment: "" }));
  await look();
  clock.set(new Date("2026-12-01T13:02:00.000Z"));
  factory.finishAgent("todo-cli", "pin-todos");
  await look();
  await settled(factory.build("todo-cli", "pin-todos"));
  await look();

  expect(clocks).toEqual([
    { seconds: 0, since: "2026-12-01T12:00:00.000Z" },
    { seconds: 300, since: undefined },
    { seconds: 300, since: "2026-12-01T13:00:00.000Z" },
    undefined,
    { seconds: 0, since: "2026-12-01T13:02:00.000Z" },
  ]);
});

it("should keep the phase clock stopped while a finding still waits for a decision", async () => {
  const clock = fakeClock(new Date("2026-12-01T12:30:00.000Z"));
  const blocked: HistoryEntry = { at: "2026-12-01T12:10:00.000Z", event: "needs-human", from: "verification", to: "verification", note: "2 findings need a decision" };
  const task = withTwoFindingsToDecide();
  const factory = createFakeFactory({ ...onABoardOf({ ...task, history: [moved(NOW.toISOString(), "done", "verification"), blocked] }), clock });

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix" }, comment: "" }));

  expect((await find(factory, "priority-levels", "todo-cli")).phase_clock).toEqual({ seconds: 600, since: undefined });
});

it("should not start the planning clock on a plan gap until the gap is answered", async () => {
  const clock = fakeClock(NOW);
  const factory = createFakeFactory({ ...onABoardOf(withTwoFindingsToDecide()), clock });
  const clocks: Task["phase_clock"][] = [];
  const look = async () => clocks.push((await find(factory, "priority-levels", "todo-cli")).phase_clock);

  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" }));
  await look();
  clock.set(new Date("2026-12-01T12:20:00.000Z"));
  await settled(factory.answer("todo-cli", "priority-levels", { questions: {}, findings: {}, comment: "Cover it." }));
  await look();

  expect(clocks).toEqual([
    { seconds: 0, since: undefined },
    { seconds: 0, since: "2026-12-01T12:20:00.000Z" },
  ]);
});

it("should fail to add if the name is taken", async () => {
  const factory = createFakeFactory(onABoardOf(aFakeTask({ slug: "add-due-dates" })));

  const refused = await failure(factory.add("todo-cli", "Anything", "add-due-dates", false));

  expect(refused).toEqual(new Refusal("task 'add-due-dates' already exists", "already-exists"));
});

it("should follow a fake log line by line, then end", async () => {
  const factory = createFakeFactory(onABoardOf(withAnEndedSession(ENDED_LOG)));
  const heard: string[] = [];
  factory.followLog("todo-cli", "shell-completions", ENDED_LOG, {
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
  const factory = createFakeFactory(onABoardOf(withAnEndedSession(ENDED_LOG)));
  const heard: string[] = [];
  factory.followLog(
    "todo-cli",
    "shell-completions",
    ENDED_LOG,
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
  const factory = createFakeFactory(onABoardOf(aFakeTask({ slug: "archive-done-todos" })));
  const log = async () => (await find(factory, "archive-done-todos", "todo-cli")).current_log;

  const before = await log();
  void factory.plan("todo-cli", "archive-done-todos");
  await vi.advanceTimersByTimeAsync(200);
  const working = await log();
  await vi.advanceTimersByTimeAsync(A_PHASE);
  const after = await log();

  expect([before, working, after]).toEqual([undefined, expect.stringMatching(/-planning\.jsonl$/), undefined]);
});

it("should list the fake activity of a project newest first, from where a full page ends", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      aFakeTask({ slug: "pin-todos" }, { history: [moved(daysAgo(4), "created", "backlog"), moved(daysAgo(1), "started", "planning")] }),
      aFakeTask({ slug: "tag-todos" }, { history: [moved(daysAgo(3), "created", "backlog"), moved(daysAgo(2), "started", "planning")] }),
    ),
  );

  const pages = [
    await settled(factory.activity("todo-cli")),
    await settled(factory.activity("todo-cli", { before: daysAgo(1), limit: 2 })),
    await settled(factory.activity("todo-cli", { before: daysAgo(3), limit: 2 })),
  ];

  expect(pages.map(({ entries, earlierFrom }) => ({ entries: entries.map((each) => [each.task, each.entry.at]), earlierFrom }))).toEqual([
    {
      entries: [
        ["pin-todos", daysAgo(1)],
        ["tag-todos", daysAgo(2)],
        ["tag-todos", daysAgo(3)],
        ["pin-todos", daysAgo(4)],
      ],
      earlierFrom: undefined,
    },
    {
      entries: [
        ["tag-todos", daysAgo(2)],
        ["tag-todos", daysAgo(3)],
      ],
      earlierFrom: daysAgo(3),
    },
    { entries: [["pin-todos", daysAgo(4)]], earlierFrom: undefined },
  ]);
});

it("should end a followed log when its fake session finishes", async () => {
  const log = "logs/20261201T114600-building.jsonl";
  const factory = createFakeFactory(
    onABoardOf(aFakeTask({ slug: "export-list-as-json", phase: "building", agent_running: true }, { sessions: [aSession({ phase: "building", log, ended: undefined, seconds: undefined, outcome: undefined })] })),
  );
  const heard: string[] = [];
  factory.followLog("todo-cli", "export-list-as-json", log, {
    line: () => heard.push("line"),
    end: () => heard.push("end"),
    fail: (message) => heard.push(`fail ${message}`),
  });

  await vi.advanceTimersByTimeAsync(1000);
  expect(heard).toEqual(["line", "line", "line", "line", "line", "line"]);

  await vi.advanceTimersByTimeAsync(A_PHASE);
  expect(heard).toEqual(["line", "line", "line", "line", "line", "line", "end"]);
  expect(factory.following("todo-cli", "export-list-as-json", log)).toEqual(0);
});

it("should give a building task its progress from its task list", async () => {
  const plan = "openspec/changes/export-list-as-json";
  const taskList = { path: `${plan}/tasks.md`, markdown: "## Tasks\n\n- [x] JSON view\n- [x] --json\n- [ ] Empty list\n- [ ] Errors\n- [ ] Help text\n" };
  const factory = createFakeFactory(
    onABoardOf(
      aFakeTask({ slug: "export-list-as-json", phase: "building", plan }, { plan_files: [taskList] }),
      aFakeTask({ slug: "priority-levels", phase: "verification", plan }, { plan_files: [taskList] }),
      aFakeTask({ slug: "archive-done-todos" }),
    ),
  );

  const progress = await Promise.all(
    ["export-list-as-json", "priority-levels", "archive-done-todos"].map(async (slug) => (await find(factory, slug, "todo-cli")).plan_progress),
  );

  expect(progress).toEqual([{ done: 2, total: 5 }, undefined, undefined]);
});

it("should move a task in the queue", async () => {
  const factory = createFakeFactory({
    ...onABoardOf(),
    scheduler: {
      max_agents: 2, running: [],
      queue: ["a-first", "b-second", "c-third"].map((task) => ({ project: "todo-cli", task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined })),
      usage_limit_resets_at: undefined,
    },
  });

  await settled(factory.moveInQueue("todo-cli", "c-third", 1));

  expect((await settled(factory.scheduler())).queue.map((entry) => entry.task)).toEqual(["a-first", "c-third", "b-second"]);
});

it("should fail to move a task that is not in the queue", async () => {
  const factory = createFakeFactory(onABoardOf(withUncommittedWork(0)));

  const refused = await failure(factory.moveInQueue("todo-cli", "shell-completions", 0));

  expect(refused).toEqual(new Refusal("task 'shell-completions' of 'todo-cli' is not in the queue"));
});

it("should leave archived fake tasks out of the board", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      anArchivedFakeTask({ slug: "pin-todos", closed_at: NOW.toISOString() }),
      anArchivedFakeTask({ slug: "todo-reminders", outcome: "cancelled", closed_at: NOW.toISOString() }),
      anArchivedFakeTask({ slug: "add-done-command", closed_at: daysAgo(8) }),
      anArchivedFakeTask({ slug: "remote-sync", outcome: "cancelled", closed_at: daysAgo(9) }),
    ),
  );

  const board = await settled(factory.board());

  expect(board[0]?.tasks.map((task) => task.slug)).toEqual(["pin-todos", "todo-reminders"]);
});

it("should list the fake archive newest first with counts", async () => {
  const archived: ArchivedTask[] = [
    { slug: "export-to-markdown", number: 3, title: "Export to markdown", description: "Export the todos as markdown.", outcome: "merged", pull_request_url: "https://github.com/o/r/pull/38", closed_at: daysAgo(8), cost_usd: 20.2, agent_seconds: 4920 },
    { slug: "remote-sync", number: 2, title: "Remote sync", description: "Sync todos with a remote server.", outcome: "cancelled", pull_request_url: undefined, closed_at: daysAgo(9), cost_usd: 6.3, agent_seconds: 2400 },
    { slug: "rewrite-in-go", number: 1, title: "Rewrite in Go", description: "Rewrite the tool in Go.", outcome: "closed", pull_request_url: "https://github.com/o/r/pull/27", closed_at: daysAgo(50), cost_usd: 48, agent_seconds: 10200 },
  ];
  const factory = createFakeFactory(
    onABoardOf(aFakeTask({ slug: "pin-todos" }), anArchivedFakeTask({ slug: "closed-today", closed_at: NOW.toISOString() }), ...archived.map((task) => anArchivedFakeTask(task))),
  );

  const archive = await settled(factory.archive("todo-cli"));

  expect(archive).toEqual({ tasks: archived, counts: { all: 3, merged: 1, closed: 1, cancelled: 1 }, more: false });
});

it("should sort the fake archive by cost and agent time", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      anArchivedFakeTask({ slug: "export-to-markdown", closed_at: daysAgo(8), cost_usd: 20.2, agent_seconds: 4920 }),
      anArchivedFakeTask({ slug: "remote-sync", outcome: "cancelled", closed_at: daysAgo(9), cost_usd: 1.1, agent_seconds: 720 }),
      anArchivedFakeTask({ slug: "sort-by-priority", closed_at: daysAgo(10), cost_usd: 46, agent_seconds: 14100 }),
      anArchivedFakeTask({ slug: "rewrite-in-go", outcome: "closed", closed_at: daysAgo(45), cost_usd: 48, agent_seconds: 10200 }),
    ),
  );

  const expensive = await settled(factory.archive("todo-cli", { sort: "cost" }));
  const longest = await settled(factory.archive("todo-cli", { sort: "longest", limit: 3 }));

  expect([expensive.tasks.map((task) => task.slug), longest.tasks.map((task) => task.slug)]).toEqual([
    ["rewrite-in-go", "sort-by-priority", "export-to-markdown", "remote-sync"],
    ["sort-by-priority", "rewrite-in-go", "export-to-markdown"],
  ]);
});

it("should answer the fake archive stats", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      anArchivedFakeTask({ slug: "a", closed_at: daysAgo(2) }, [aPaidSession("planning", 2, 600), aPaidSession("building", 8, 1800)]),
      anArchivedFakeTask({ slug: "b", outcome: "cancelled", closed_at: daysAgo(5) }, [aPaidSession("planning", 1, 300)]),
      anArchivedFakeTask({ slug: "c", closed_at: daysAgo(10) }, [aPaidSession("building", 4, 1000), aPaidSession("verification", 1.5, 200), aPaidSession("revise", 0.5, 100)]),
      anArchivedFakeTask({ slug: "older", closed_at: daysAgo(40) }, [aPaidSession("building", 50, 9000)]),
    ),
  );

  const stats = await settled(factory.archiveStats("todo-cli"));

  expect(stats).toEqual({
    tasks_merged: 2,
    spent_usd: 17,
    median_agent_seconds: 1300,
    median_cost_usd: 6,
    cost_by_phase: { planning: 3, building: 12, verification: 1.5, publishing: 0, review: 0.5 },
  });
});

it("should search, filter and page the fake archive", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      anArchivedFakeTask({ slug: "pin-todos", closed_at: daysAgo(8) }),
      ...["web-dashboard", "remote-sync", "interactive-mode", "encrypted-storage", "dark-theme"].map((slug, index) =>
        anArchivedFakeTask({ slug, outcome: "cancelled", closed_at: daysAgo(index + 9), ...(slug === "remote-sync" && { description: "Sync todos with a remote server." }) }),
      ),
      anArchivedFakeTask({ slug: "rewrite-in-go", outcome: "closed", closed_at: daysAgo(15) }),
    ),
  );

  const found = await settled(factory.archive("todo-cli", { search: " SYNC " }));
  const cancelled = await settled(factory.archive("todo-cli", { outcome: "cancelled", limit: 2 }));
  const second = await settled(factory.archive("todo-cli", { outcome: "cancelled", offset: 2, limit: 2 }));

  expect([found.tasks.map((task) => task.slug), found.counts]).toEqual([
    ["remote-sync"],
    { all: 1, merged: 0, closed: 0, cancelled: 1 },
  ]);
  expect([cancelled.tasks.map((task) => task.slug), cancelled.more, cancelled.counts.all]).toEqual([["web-dashboard", "remote-sync"], true, 7]);
  expect([second.tasks.map((task) => task.slug), second.more]).toEqual([["interactive-mode", "encrypted-storage"], true]);
});

it("should mark an archived fake task in its view", async () => {
  const factory = createFakeFactory(
    onABoardOf(
      anArchivedFakeTask({ slug: "remote-sync", outcome: "cancelled", closed_at: daysAgo(9) }),
      anArchivedFakeTask({ slug: "pin-todos", closed_at: NOW.toISOString() }),
    ),
  );

  const [archived, today] = await Promise.all([settled(factory.task("todo-cli", "remote-sync")), settled(factory.task("todo-cli", "pin-todos"))]);

  expect([archived.task.archived, today.task.archived]).toEqual([true, false]);
});

it("should remove an image of a fake backlog task", async () => {
  const factory = createFakeFactory(onABoardOf(withImages("share-a-list", "backlog", "01-sketch.png", "02-flow.png")));

  await settled(factory.detach("todo-cli", "share-a-list", "01-sketch.png"));
  const detail = await settled(factory.task("todo-cli", "share-a-list"));

  expect(detail.attachments.map((attachment) => attachment.name)).toEqual(["02-flow.png"]);
});

it("should refuse to remove an image of a fake task past the backlog", async () => {
  const factory = createFakeFactory(onABoardOf(withImages("add-due-dates", "ready-to-build", "01-sketch.png")));

  const refused = factory.detach("todo-cli", "add-due-dates", "01-sketch.png").then(
    () => "removed",
    (error: Error) => error.message,
  );
  await vi.advanceTimersByTimeAsync(A_PHASE);

  expect(await refused).toEqual("cannot remove images from a task in ready-to-build");
});

it("should seed a task in each state of the task screen", async () => {
  // The one test of the demo board itself: demo mode shows each state.
  const factory = createFakeFactory({ ...onABoardOf(), projects: seedProjects(NOW) });

  const [project] = await settled(factory.board());
  const needs = new Set(project!.tasks.map((task) => needOf(task, { ready: true, missing: [] })));

  expect(["questions", "findings", "plan-gap", "blocked", "plan", "approve", "agent", "start", "review"].filter((need) => !needs.has(need as Need))).toEqual([]);
});

it("should say a review waiting for approval waits on the human", async () => {
  const factory = createFakeFactory(onABoardOf(aFakeTask({ slug: "todo-templates", phase: "review", waiting_for: "approval" })));

  const review = await find(factory, "todo-templates", "todo-cli");

  expect([review.phase, review.waiting_for, review.waits_on]).toEqual(["review", "approval", "human"]);
});

it("should say a task in review or merging waits on its pull request", async () => {
  const factory = createFakeFactory(
    onABoardOf(aFakeTask({ slug: "sort-by-created-date", phase: "review", waiting_for: "checks" }), aFakeTask({ slug: "todo-stats", phase: "merging" })),
  );

  const [watched, merging] = [await find(factory, "sort-by-created-date", "todo-cli"), await find(factory, "todo-stats", "todo-cli")];

  expect([watched.phase, watched.waits_on, merging.phase, merging.waits_on]).toEqual(["review", "pull-request", "merging", "pull-request"]);
});

/** The log of a building session whose agent exited without an outcome. */
const ENDED_LOG = "20261201T115800Z-building.jsonl";

/** A fake whose project todo-cli holds only `tasks`, at `NOW`, with agents
 * that finish a phase in 6 seconds and logs sent a line every 40 ms. */
function onABoardOf(...tasks: FakeTask[]): FakeFactoryOptions {
  return { projects: [aFakeProject(tasks)], clock: fakeClock(NOW), delays: { line: 40, agent: 6000 } };
}

/** `count` days before `NOW`. */
function daysAgo(count: number): string {
  return new Date(NOW.getTime() - count * 24 * 60 * 60_000).toISOString();
}

/** The task moved into `to` at `at`, by `event`. */
function moved(at: string, event: string, to: Phase): HistoryEntry {
  return { at, event, from: "backlog", to, note: undefined };
}

/** A task stopped in building, whose worktree holds `files` files not committed. */
function withUncommittedWork(files: number): FakeTask {
  return aFakeTask({ slug: "shell-completions", phase: "building", blocked: "gate failed: lint" }, { uncommitted_files: files });
}

/** A task stopped in verification on two findings to decide: one to fix in the code, one about the plan. */
function withTwoFindingsToDecide(): FakeTask {
  const finding = (id: string, category: Finding["category"], recommendation: Finding["recommendation"]): Finding => ({
    id,
    severity: "medium",
    category,
    location: "src/todo.rs:42",
    summary: `Finding ${id}`,
    status: "needs-decision",
    risk: "Some risk.",
    recommendation,
  });
  return aFakeTask(
    { slug: "priority-levels", phase: "verification", blocked: "2 findings need a decision" },
    { asked: true, audited: true, findings: [finding("F2", "correctness", "fix"), finding("F4", "plan", "plan")] },
  );
}

/** A task stopped in building whose one session, logged in `log`, ended without an outcome. */
function withAnEndedSession(log: string): FakeTask {
  return aFakeTask(
    { slug: "shell-completions", phase: "building", blocked: "the agent stalled" },
    { sessions: [aSession({ phase: "building", log, ended: "the agent exited with status 1", seconds: 75, outcome: undefined })] },
  );
}

/** The task `slug` in `phase`, with PNG images attached as `names`. */
function withImages(slug: string, phase: Phase, ...names: string[]): FakeTask {
  return aFakeTask(
    { slug, phase },
    {
      attachments: names.map((name) => ({ name, media_type: "image/png", bytes: 4, path: `~/.factory/tasks/${slug}/attachments/${name}` })),
      images: Object.fromEntries(names.map((name) => [name, new Blob([new Uint8Array([1, 2, 3, 4])], { type: "image/png" })])),
    },
  );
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
