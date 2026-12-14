import { expect, it } from "vitest";
import type { Phase, ProjectBoard, Readiness, Task, TimelineEntry } from "../api/factory";
import { createServerEvents, type EventStream } from "../api/server-events";
import type { SystemNotification, SystemNotifications, NotificationTarget } from "../api/system-notifications";
import { READY } from "../test-support/fake-board";
import { createWaitingNotifier } from "./waiting-notifier";

const TARGET: NotificationTarget = { project: "todo-cli", task: "add-tags" };

it("should notify when a task starts waiting on the human", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = { board: () => Promise.resolve([board([task({ phase: "ready-to-build" })])]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await settled();

  expect(notifications.shown).toEqual([
    { title: "todo-cli: add-tags", body: "The plan is ready for you to judge.", target: TARGET },
  ]);
});

it("should notify again when a task starts waiting again", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const reads = heldReads();
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), reads.factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await reads.answer([board([task({ blocked: "1 question", open_questions: 1 })])]);
  stream.say({ project: "todo-cli", task: "add-tags", kind: "changed" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await reads.answer([board([task({ phase: "ready-to-build" })])]);

  expect(notifications.shown).toEqual([
    { title: "todo-cli: add-tags", body: "1 question for you in Planning.", target: TARGET },
    { title: "todo-cli: add-tags", body: "The plan is ready for you to judge.", target: TARGET },
  ]);
});

it("should notify each task with its own reason if several start waiting at once", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const reads = heldReads();
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), reads.factory, notifications);
  const planned = task({ phase: "ready-to-build" });
  const asking = task({ slug: "json-output", phase: "building", blocked: "2 questions", open_questions: 2 });
  const capped = task({ slug: "fix-dates", phase: "publishing", blocked: "round cap reached in publishing; gate failed: ci green" });
  const boards = [board([planned, asking]), { ...board([capped]), name: "api" }];

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "json-output", kind: "waits-on-human" });
  stream.say({ project: "api", task: "fix-dates", kind: "waits-on-human" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await reads.answer(boards);
  await reads.answer(boards);
  await reads.answer(boards);

  expect(notifications.shown).toEqual([
    {
      title: "todo-cli: json-output",
      body: "2 questions for you in Building.",
      target: { project: "todo-cli", task: "json-output" },
    },
    {
      title: "api: fix-dates",
      body: "Round cap reached in Publishing: gate failed: ci green",
      target: { project: "api", task: "fix-dates" },
    },
    { title: "todo-cli: add-tags", body: "The plan is ready for you to judge.", target: TARGET },
  ]);
});

it("should ignore what is not a task starting to wait on the human", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = { board: () => Promise.resolve([board([task({ phase: "ready-to-build" })])]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.connect();
  stream.say({ project: "todo-cli", task: "add-tags", kind: "changed" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-started" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  stream.say({ project: "todo-cli", task: undefined, kind: "waits-on-human" });
  stream.connect();
  await settled();

  expect(notifications.shown).toEqual([]);
});

it("should skip a task that was answered before the app read it", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const reads = heldReads();
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), reads.factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "changed" });
  await reads.answer([board([task({ phase: "building", waits_on: "agent" })])]);

  expect(reads.asked()).toEqual(1);
  expect(notifications.shown).toEqual([]);
});

it("should skip a task that is gone", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = { board: () => Promise.resolve([board([])]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  stream.say({ project: "gone", task: "add-tags", kind: "waits-on-human" });
  await settled();

  expect(notifications.shown).toEqual([]);
});

it("should notify without the reason if the project's tasks cannot be read", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = { board: () => Promise.resolve([{ ...board([]), error: "tasks.json is not valid" }]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await settled();

  expect(notifications.shown).toEqual([{ title: "todo-cli: add-tags", body: "Waiting on you.", target: TARGET }]);
});

it("should notify without the reason if the server does not answer", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = { board: () => Promise.reject<ProjectBoard[]>(new Error("the server is away")), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await settled();

  expect(notifications.shown).toEqual([{ title: "todo-cli: add-tags", body: "Waiting on you.", target: TARGET }]);
});

it("should open the task of a notification the human clicks", () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const opened: NotificationTarget[] = [];
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), { board: () => Promise.resolve([]), timeline: noTimeline }, notifications);

  notifier.start((target) => opened.push(target));
  notifications.click(TARGET);

  expect(opened).toEqual([TARGET]);
});

it("should stop notifying and opening once stopped", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const opened: NotificationTarget[] = [];
  const factory = { board: () => Promise.resolve([board([task({ phase: "ready-to-build" })])]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  const stop = notifier.start((target) => opened.push(target));
  stop();
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  notifications.click(TARGET);
  await settled();

  expect(notifications.shown).toEqual([]);
  expect(opened).toEqual([]);
  expect(stream.closed).toEqual(1);
});

it("should notify a phase that passed with the new phase", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "verification", waits_on: "agent", agent_running: true })])]),
    timeline: () => Promise.resolve([
      session({ seconds: 39 * 60, outcome: "done" }),
      gate(true),
      history("done", "building", "verification"),
      session({ phase: "verification", at: "2026-12-04T11:40:00+00:00", ended: undefined }),
    ]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  await settled();

  expect(notifications.shown).toEqual([
    { title: "todo-cli: add-tags", body: "Building agent finished after 39m 0s: checks passed, now in Verification.", target: TARGET },
  ]);
});

it("should notify a failed gate round with its round", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "building", waits_on: "agent", failed_gates: 1, round_cap: 2 })])]),
    timeline: () => Promise.resolve([session({ outcome: "done" }), gate(false, ["lint"])]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  await settled();

  expect(notifications.shown.map((shown) => shown.body)).toEqual([
    "Building agent finished after 1m 15s: checks failed (lint), round 1 of 2. An agent tries again.",
  ]);
});

it("should notify a session that reported nothing", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "building", waits_on: "agent", failed_gates: 1, round_cap: 2 })])]),
    timeline: () => Promise.resolve([session({ outcome: undefined }), history("agent stalled", "building", "building")]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  await settled();

  expect(notifications.shown.map((shown) => shown.body)).toEqual([
    "Building agent finished after 1m 15s: it reported nothing, round 1 of 2. An agent tries again.",
  ]);
});

it("should notify a session that ended with nothing more to say", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "building", waits_on: "agent" })])]),
    timeline: () => Promise.resolve([session({ outcome: "done" })]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  await settled();

  expect(notifications.shown.map((shown) => shown.body)).toEqual(["Building agent finished after 1m 15s."]);
});

it("should not notify an ended phase that waits on the human", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "planning", waits_on: "human", blocked: "the planner has questions", open_questions: 2 })])]),
    timeline: () => Promise.resolve([session({ phase: "planning", outcome: "needs-human" }), history("needs-human", "planning", "planning")]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  stream.say({ project: "todo-cli", task: "add-tags", kind: "waits-on-human" });
  await settled();

  expect(notifications.shown.map((shown) => shown.body)).toEqual(["2 questions for you in Planning."]);
});

it("should not notify an ended phase whose run failed", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const factory = {
    board: () => Promise.resolve([board([task({ phase: "verification", waits_on: "agent", problem: "task 'add-tags' has no worktree to work in" })])]),
    timeline: (): Promise<TimelineEntry[]> => Promise.resolve([
      session({ outcome: "done" }),
      gate(true),
      history("done", "building", "verification"),
      { kind: "run-failed", at: "2026-12-04T11:40:00+00:00", phase: "verification", message: "task 'add-tags' has no worktree to work in" },
    ]),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "add-tags", kind: "agent-finished" });
  await settled();

  expect(notifications.shown).toEqual([]);
});

it("should notify a failed run with the task's problem", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const nowhere = task({ slug: "a-nowhere", phase: "building", waits_on: "agent", problem: "task 'a-nowhere' has no worktree to work in" });
  const factory = { board: () => Promise.resolve([board([nowhere, task({ slug: "no-problem", waits_on: "agent" })])]), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  stream.say({ project: "todo-cli", task: "a-nowhere", kind: "run-failed" });
  stream.say({ project: "todo-cli", task: "no-problem", kind: "run-failed" });
  stream.say({ project: "todo-cli", task: "gone", kind: "run-failed" });
  await settled();

  expect(notifications.shown).toEqual([
    {
      title: "todo-cli: a-nowhere",
      body: "No agent started: task 'a-nowhere' has no worktree to work in",
      target: { project: "todo-cli", task: "a-nowhere" },
    },
    { title: "todo-cli: no-problem", body: "No agent started.", target: { project: "todo-cli", task: "no-problem" } },
  ]);
});

it("should notify a project that stopped being ready", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const readiness = readinessOf(READY);
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), readiness.factory, notifications);

  notifier.start(() => {});
  await settled();
  readiness.set({ ready: false, missing: [NO_PLANNING_PLAYBOOK] });
  stream.say({ project: "yarrtube", task: undefined, kind: "changed" });
  await settled();

  expect(notifications.shown).toEqual([
    { title: "yarrtube", body: `Not ready: ${NO_PLANNING_PLAYBOOK}`, target: { project: "yarrtube", task: undefined } },
  ]);
});

it("should notify a project that became ready again", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const readiness = readinessOf({ ready: false, missing: [NO_PLANNING_PLAYBOOK] });
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), readiness.factory, notifications);

  notifier.start(() => {});
  await settled();
  readiness.set(READY);
  stream.say({ project: "yarrtube", task: undefined, kind: "changed" });
  await settled();

  expect(notifications.shown).toEqual([
    { title: "yarrtube", body: "Ready again: agents can start.", target: { project: "yarrtube", task: undefined } },
  ]);
});

it("should read again how ready each project is when the stream connects", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const readiness = readinessOf(READY);
  let reads = 0;
  const factory = {
    ...readiness.factory,
    board: () => (++reads === 1 ? Promise.reject<ProjectBoard[]>(new Error("the server is away")) : readiness.factory.board()),
  };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  await settled();
  stream.connect();
  await settled();
  readiness.set({ ready: false, missing: [NO_PLANNING_PLAYBOOK] });
  stream.say({ project: "yarrtube", task: undefined, kind: "changed" });
  await settled();

  expect(notifications.shown).toEqual([
    { title: "yarrtube", body: `Not ready: ${NO_PLANNING_PLAYBOOK}`, target: { project: "yarrtube", task: undefined } },
  ]);
});

it("should not notify a project's readiness on the first read", async () => {
  const stream = fakeStream();
  const notifications = fakeNotifications();
  const notReady = { ...board([]), name: "yarrtube", readiness: { ready: false, missing: [NO_PLANNING_PLAYBOOK] } };
  const boards = [[notReady], [notReady], [notReady, { ...notReady, name: "api" }]];
  const factory = { board: () => Promise.resolve(boards.shift() ?? []), timeline: noTimeline };
  const notifier = createWaitingNotifier(createServerEvents("http://lab:7777", stream.open), factory, notifications);

  notifier.start(() => {});
  await settled();
  stream.say({ project: "yarrtube", task: undefined, kind: "changed" });
  await settled();
  stream.say({ project: "api", task: undefined, kind: "changed" });
  await settled();

  expect(notifications.shown).toEqual([]);
});

const NO_PLANNING_PLAYBOOK = "no playbook declared for planning; set `playbook` under [planning] in the config";

/** A factory whose only project, yarrtube, is as ready as the test sets it. */
function readinessOf(initial: Readiness) {
  let readiness = initial;
  return {
    factory: { board: () => Promise.resolve([{ ...board([]), name: "yarrtube", readiness }]), timeline: noTimeline },
    set: (changed: Readiness) => {
      readiness = changed;
    },
  };
}

/** A building session that ended, as the timeline says it. */
function session(changes: Partial<Extract<TimelineEntry, { kind: "session" }>>): TimelineEntry {
  return {
    kind: "session",
    at: "2026-12-04T11:00:00+00:00",
    phase: "building",
    log: "20261204T110000Z-building.jsonl",
    ended: "the agent ended",
    seconds: 75,
    outcome: undefined,
    usage: undefined,
    ...changes,
  };
}

/** A gate round after a building session, failed on `failed`. */
function gate(passed: boolean, failed: string[] = []): TimelineEntry {
  return {
    kind: "gate",
    at: "2026-12-04T11:39:00+00:00",
    phase: "building",
    passed,
    checks: ["build", "test", "lint"].map((name) => ({ name, passed: !failed.includes(name), detail: "" })),
  };
}

function history(event: string, from: Phase, to: Phase): TimelineEntry {
  return { kind: "history", at: "2026-12-04T11:39:30+00:00", phase: to, event, from, to, note: undefined };
}

/** A timeline with nothing in it. */
function noTimeline(): Promise<TimelineEntry[]> {
  return Promise.resolve([]);
}

/** A factory whose board is read when the test answers: the reads are
 * answered in the order they were asked. The read the notifier makes when
 * it starts, to know how ready each project is, is answered at once, with
 * no projects, and not counted. */
function heldReads() {
  const waiting: ((boards: ProjectBoard[]) => void)[] = [];
  let asked = -1;
  return {
    factory: {
      board: () => {
        asked += 1;
        return asked === 0 ? Promise.resolve([]) : new Promise<ProjectBoard[]>((resolve) => waiting.push(resolve));
      },
      timeline: noTimeline,
    },
    asked: () => asked,
    /** Answers the oldest read, and lets what waited for it finish. */
    answer: async (boards: ProjectBoard[]) => {
      waiting.shift()?.(boards);
      await settled();
    },
  };
}

/** The system's notifications, kept in memory. */
function fakeNotifications() {
  const listeners = new Set<(target: NotificationTarget) => void>();
  const shown: SystemNotification[] = [];
  const notifications: SystemNotifications = {
    show: (notification) => {
      shown.push(notification);
      return Promise.resolve();
    },
    onOpen: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
  return Object.assign(notifications, {
    shown,
    click: (target: NotificationTarget) => listeners.forEach((listener) => listener(target)),
  });
}

/** An event stream a test speaks through, in the place of `EventSource`. */
function fakeStream() {
  const streams: EventStream[] = [];
  const state = { closed: 0 };
  return Object.assign(state, {
    open: (): EventStream => {
      const stream: EventStream = {
        onmessage: null,
        onopen: null,
        onerror: null,
        readyState: 1,
        addEventListener: () => undefined,
        close: () => {
          state.closed += 1;
        },
      };
      streams.push(stream);
      return stream;
    },
    say: (event: unknown) => streams[streams.length - 1]?.onmessage?.({ data: JSON.stringify(event) }),
    connect: () => streams[streams.length - 1]?.onopen?.(),
  });
}

/** Lets what the events started (reading the board, notifying) finish. */
function settled(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function board(tasks: Task[]): ProjectBoard {
  return { name: "todo-cli", repository: "/home/lab/todo-cli", tasks, error: undefined, readiness: READY };
}

function task(changes: Partial<Task>): Task {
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
