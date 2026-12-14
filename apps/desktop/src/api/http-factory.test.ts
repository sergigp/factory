import { afterEach, expect, it, vi } from "vitest";
import { Refusal, type ProjectBoard, type Task } from "./factory";
import { READ_DEADLINE_MS, createHttpFactory, type LogStream } from "./http-factory";
import { createServerEvents, type EventStream, type ServerEvents } from "./server-events";
import { READY } from "../test-support/fake-board";
import type { z } from "zod";
import type { WireProjectBoard } from "./wire/project-board";
import type { WireTask } from "./wire/task";

const SERVER = "http://lab:7777";

afterEach(() => {
  vi.useRealTimers();
});

it("should fail a read the server does not answer in 20 seconds", async () => {
  vi.useFakeTimers();
  const server = stubServer(["hangs"]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = factory.board().then(
    () => "answered",
    (error: Error) => error.message,
  );
  await vi.advanceTimersByTimeAsync(READ_DEADLINE_MS - 1);
  const early = await Promise.race([failed, Promise.resolve("still waiting")]);
  await vi.advanceTimersByTimeAsync(1);

  expect([early, await failed]).toEqual([
    "still waiting",
    "the factory server at http://lab:7777 did not answer in 20 seconds",
  ]);
});

it("should send the next read after one timed out", async () => {
  vi.useFakeTimers();
  const server = stubServer(["hangs", answer(200, [wireBoard([wireTask("add-tags")])])]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const first = factory.board().catch(() => undefined);
  await vi.advanceTimersByTimeAsync(READ_DEADLINE_MS);
  await first;
  const second = await factory.board();

  expect(second).toEqual([board([task("add-tags")])]);
  expect(server.requests.map((request) => request.url)).toEqual([
    "http://lab:7777/api/v1/tasks",
    "http://lab:7777/api/v1/tasks",
  ]);
});

it("should fail a read whose answer stops halfway in 20 seconds", async () => {
  vi.useFakeTimers();
  const server = stubServer(["stalls"]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = factory.board().then(
    () => "answered",
    (error: Error) => error.message,
  );
  await vi.advanceTimersByTimeAsync(READ_DEADLINE_MS);

  expect(await failed).toEqual("the factory server at http://lab:7777 did not answer in 20 seconds");
});

it("should fail an attachment the server does not send in 20 seconds", async () => {
  vi.useFakeTimers();
  const server = stubServer(["hangs"]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = factory.attachment("todo-cli", "add-due-dates", "01-bug.png").then(
    () => "sent",
    (error: Error) => error.message,
  );
  await vi.advanceTimersByTimeAsync(READ_DEADLINE_MS);

  expect(await failed).toEqual("the factory server at http://lab:7777 did not answer in 20 seconds");
});

it("should wait for a write however long it takes", async () => {
  vi.useFakeTimers();
  const slow = () => new Promise<Response>((resolve) => setTimeout(() => resolve(answer(200, wireTask("add-tags"))), 60_000));
  const server = stubServer([slow]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const planned = factory.plan("todo-cli", "add-tags");
  await vi.advanceTimersByTimeAsync(60_000);
  await planned;

  expect(server.signals).toEqual([undefined]);
});

it("should list every project with its tasks", async () => {
  const server = stubServer([answer(200, [wireBoard([wireTask("add-tags")])])]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const listed = await factory.board();

  expect(listed).toEqual([board([task("add-tags")])]);
  expect(server.requests).toEqual([{ method: "GET", url: "http://lab:7777/api/v1/tasks", body: undefined }]);
});

it("should show a task with its questions, findings, history, plan and sessions", async () => {
  const server = stubServer([
    answer(200, wireTask("add-tags")),
    answer(200, { slug: "add-tags", open: 0, questions: [] }),
    answer(200, { slug: "add-tags", open: 0, findings: [] }),
    answer(200, [{ at: "2026-12-01T10:00:00+00:00", event: "created", from: "backlog", to: "backlog", note: null }]),
    answer(200, { slug: "add-tags", files: [{ path: "proposal.md", content: "## Why\n" }] }),
    answer(200, {
      slug: "add-tags",
      entries: [
        {
          kind: "session",
          at: "2026-12-01T10:15:00+00:00",
          phase: "planning",
          log: "20261201T101500Z-planning.jsonl",
          ended: null,
          seconds: null,
          outcome: null,
        },
      ],
    }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const detail = await factory.task("todo-cli", "add-tags");

  expect(detail).toEqual({
    task: task("add-tags"),
    questions: [],
    findings: [],
    history: [{ at: "2026-12-01T10:00:00+00:00", event: "created", from: "backlog", to: "backlog" }],
    plan_files: [{ path: "proposal.md", markdown: "## Why\n" }],
    sessions: [{ at: "2026-12-01T10:15:00+00:00", phase: "planning", log: "20261201T101500Z-planning.jsonl" }],
    attachments: [],
  });
  expect(server.requests.map((request) => request.url)).toEqual([
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/questions",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/findings",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/history",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/plan",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/timeline",
  ]);
});

it("should read where the plan was read from", async () => {
  const source = { folder: "openspec/changes/archive/2026-12-07-add-tags", branch: "main" };
  const reads = (plan: object) =>
    stubServer([
      answer(200, wireTask("add-tags")),
      answer(200, { slug: "add-tags", open: 0, questions: [] }),
      answer(200, { slug: "add-tags", open: 0, findings: [] }),
      answer(200, []),
      answer(200, plan),
      answer(200, { slug: "add-tags", entries: [] }),
    ]);
  const read = async (plan: object) => (await createHttpFactory(SERVER, reads(plan).fetch, noEvents()).task("todo-cli", "add-tags")).plan_source;

  const sources = [await read({ slug: "add-tags", files: [], source }), await read({ slug: "add-tags", files: [] })];

  expect(sources).toEqual([source, undefined]);
});

it("should read the branch a cancel kept", async () => {
  const read = async (fields: object) => {
    const server = stubServer([
      answer(200, { ...wireTask("add-tags"), ...fields }),
      answer(200, { slug: "add-tags", open: 0, questions: [] }),
      answer(200, { slug: "add-tags", open: 0, findings: [] }),
      answer(200, []),
      answer(200, { slug: "add-tags", files: [] }),
      answer(200, { slug: "add-tags", entries: [] }),
    ]);
    return (await createHttpFactory(SERVER, server.fetch, noEvents()).task("todo-cli", "add-tags")).task.kept_branch;
  };

  const kept = [await read({ kept_branch: "add-tags" }), await read({ kept_branch: null }), await read({})];

  expect(kept).toEqual(["add-tags", undefined, undefined]);
});

it("should read the sessions from the timeline", async () => {
  const server = stubServer([
    answer(200, wireTask("add-tags")),
    answer(200, { slug: "add-tags", open: 0, questions: [] }),
    answer(200, { slug: "add-tags", open: 0, findings: [] }),
    answer(200, []),
    answer(200, { slug: "add-tags", files: [] }),
    answer(200, {
      slug: "add-tags",
      entries: [
        { kind: "history", at: "2026-12-01T10:00:00+00:00", phase: "backlog", event: "created", from: "backlog", to: "backlog", note: null },
        {
          kind: "session",
          at: "2026-12-01T10:15:00+00:00",
          phase: "planning",
          log: "20261201T101500Z-planning.jsonl",
          ended: "the agent ended",
          seconds: 75,
          outcome: "done",
        },
        { kind: "gate", at: "2026-12-01T10:16:00+00:00", phase: "planning", passed: true, checks: [] },
      ],
    }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const detail = await factory.task("todo-cli", "add-tags");

  expect([detail.sessions, server.requests[server.requests.length - 1]?.url]).toEqual([
    [
      {
        at: "2026-12-01T10:15:00+00:00",
        phase: "planning",
        log: "20261201T101500Z-planning.jsonl",
        ended: "the agent ended",
        seconds: 75,
        outcome: "done",
      },
    ],
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/timeline",
  ]);
});

it("should read the usage of each session from the timeline", async () => {
  const usage = { cost_usd: 1.04, output_tokens: 9982, cache_write_tokens: 59690 };
  const ended = { ended: "the agent ended", seconds: 75, outcome: "done" };
  const server = stubServer([
    answer(200, wireTask("add-tags")),
    answer(200, { slug: "add-tags", open: 0, questions: [] }),
    answer(200, { slug: "add-tags", open: 0, findings: [] }),
    answer(200, []),
    answer(200, { slug: "add-tags", files: [] }),
    answer(200, {
      slug: "add-tags",
      entries: [
        { kind: "session", at: "2026-12-01T10:15:00+00:00", phase: "planning", log: "20261201T101500Z-planning.jsonl", ...ended, usage },
        { kind: "session", at: "2026-12-01T10:30:00+00:00", phase: "building", log: "20261201T103000Z-building.jsonl", ...ended },
      ],
    }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const detail = await factory.task("todo-cli", "add-tags");

  expect(detail.sessions).toEqual([
    { at: "2026-12-01T10:15:00+00:00", phase: "planning", log: "20261201T101500Z-planning.jsonl", ...ended, usage },
    { at: "2026-12-01T10:30:00+00:00", phase: "building", log: "20261201T103000Z-building.jsonl", ...ended },
  ]);
});

it("should add a task", async () => {
  const server = stubServer([answer(200, wireTask("add-tags"))]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const added = await factory.add("todo-cli", "Add tags", undefined, false);

  expect(added).toEqual(task("add-tags"));
  expect(server.requests).toEqual([
    {
      method: "POST",
      url: "http://lab:7777/api/v1/projects/todo-cli/tasks",
      body: { description: "Add tags", slug: null, auto_build: false },
    },
  ]);
});

it("should edit a task", async () => {
  const server = stubServer([answer(200, wireTask("archive-done-todos"))]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.edit("todo-cli", "archive-done-todos", "Move finished todos into an archive file, one per month.");

  expect(server.requests).toEqual([
    {
      method: "POST",
      url: "http://lab:7777/api/v1/projects/todo-cli/tasks/archive-done-todos/edit",
      body: { description: "Move finished todos into an archive file, one per month." },
    },
  ]);
});

it("should answer a blocked task", async () => {
  const server = stubServer([answer(200, wireTask("add-tags"))]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.answer("todo-cli", "add-tags", { questions: { Q1: "b" }, findings: { F2: "fix" }, comment: " " });

  expect(server.requests).toEqual([
    {
      method: "POST",
      url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/answer",
      body: {
        answers: [{ question: "Q1", answer: "b" }],
        decisions: [{ finding: "F2", decision: "fix" }],
        comment: null,
      },
    },
  ]);
});

it("should attach an image as its bytes", async () => {
  const server = stubServer([answer(200, { name: "01-bug.png", media_type: "image/png", bytes: 4, path: "/srv/01-bug.png" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());
  const image = new File([new Uint8Array([137, 80, 78, 71])], "bug.png", { type: "image/png" });

  await factory.attach("todo-cli", "add-due-dates", image);

  expect([server.requests, server.headers]).toEqual([
    [{ method: "POST", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-due-dates/attachments?name=bug.png", body: image }],
    [{ "content-type": "image/png" }],
  ]);
});

it("should attach an image and answer what the factory stored", async () => {
  const stored = { name: "01-bug.png", media_type: "image/png", bytes: 4, path: "/srv/01-bug.png" };
  const server = stubServer([answer(200, stored)]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());
  const image = new File([new Uint8Array([137, 80, 78, 71])], "bug.png", { type: "image/png" });

  const attached = await factory.attach("todo-cli", "add-due-dates", image);

  expect([attached, server.requests]).toEqual([stored, [{ method: "POST", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-due-dates/attachments?name=bug.png", body: image }]]);
});

it("should remove an image of a task", async () => {
  const server = stubServer([answer(200, { name: "01-sketch.png", media_type: "image/png", bytes: 4, path: "/srv/01-sketch.png" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.detach("todo-cli", "remote-sync", "01-sketch.png");

  expect(server.requests).toEqual([{ method: "DELETE", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/remote-sync/attachments/01-sketch.png", body: undefined }]);
});

it("should read an attachment as a blob", async () => {
  const server = stubServer([new Response(new Uint8Array([137, 80, 78, 71]), { status: 200, headers: { "content-type": "image/png" } })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const image = await factory.attachment("todo-cli", "add-due-dates", "01-bug.png");

  expect([image.type, Array.from(new Uint8Array(await image.arrayBuffer())), server.requests]).toEqual([
    "image/png",
    [137, 80, 78, 71],
    [{ method: "GET", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-due-dates/attachments/01-bug.png", body: undefined }],
  ]);
});

it("should give a task detail the attachments of its status", async () => {
  const attachments = [
    { name: "01-bug.png", media_type: "image/png", bytes: 4, path: "/srv/tasks/add-tags/attachments/01-bug.png" },
    { name: "02-mockup.jpg", media_type: "image/jpeg", bytes: 7, path: "/srv/tasks/add-tags/attachments/02-mockup.jpg" },
  ];
  const parts = (status: WireJson<typeof WireTask>) => [
    answer(200, status),
    answer(200, { slug: "add-tags", open: 0, questions: [] }),
    answer(200, { slug: "add-tags", open: 0, findings: [] }),
    answer(200, []),
    answer(200, { slug: "add-tags", files: [] }),
    answer(200, { slug: "add-tags", entries: [] }),
  ];
  const server = stubServer([...parts({ ...wireTask("add-tags"), attachments }), ...parts(wireTask("add-tags"))]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const withImages = await factory.task("todo-cli", "add-tags");
  const without = await factory.task("todo-cli", "add-tags");

  expect([withImages.attachments, without.attachments]).toEqual([attachments, []]);
});

it("should cancel and discard the work if told to", async () => {
  const server = stubServer([answer(200, wireTask("add-tags"))]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.cancel("todo-cli", "add-tags", true);

  expect(server.requests).toEqual([
    { method: "POST", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/cancel", body: { force: true } },
  ]);
});

it("should move a task in the queue", async () => {
  const server = stubServer([answer(200, { max_agents: 1, paused: false, paused_projects: [], usage_limit_resets_at: null, running: [], queue: [] })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.moveInQueue("todo-cli", "add-tags", 0);

  expect(server.requests).toEqual([
    {
      method: "POST",
      url: "http://lab:7777/api/v1/scheduler/queue/move",
      body: { project: "todo-cli", task: "add-tags", position: 0 },
    },
  ]);
});

it("should read the log of an agent session", async () => {
  const server = stubServer([answer(200, { name: "20261201T101500Z-planning.jsonl", content: "{}\n" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const log = await factory.log("todo-cli", "add-tags", "20261201T101500Z-planning.jsonl");

  expect(log).toEqual("{}\n");
  expect(server.requests.map((request) => request.url)).toEqual([
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?name=20261201T101500Z-planning.jsonl",
  ]);
});

it("should send in the query a name a path cannot carry", async () => {
  const server = stubServer([answer(200, { slug: "x", phase: "backlog" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.remove("my project", "..");

  expect(server.requests).toEqual([
    { method: "DELETE", url: "http://lab:7777/api/v1/projects/-/tasks/-?project=my+project&task=..", body: undefined },
  ]);
});

it("should follow a log by name and pass each line, then end", () => {
  const logs = fakeLogStream();
  const factory = createHttpFactory(SERVER, stubServer([]).fetch, noEvents(), logs.open);
  const heard: string[] = [];

  factory.followLog("todo-cli", "add-tags", "20261201T101500Z-planning.jsonl", listenerOf(heard));
  logs.say("one");
  logs.say("two");
  logs.end();

  expect(heard).toEqual(["line one", "line two", "end"]);
  expect(logs.opened).toEqual(["http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?follow=true&name=20261201T101500Z-planning.jsonl"]);
  expect(logs.closed).toEqual(1);
});

it("should follow only the last lines of a log if told a tail", () => {
  const logs = fakeLogStream();
  const factory = createHttpFactory(SERVER, stubServer([]).fetch, noEvents(), logs.open);

  factory.followLog("todo-cli", "add-tags", "20261201T101500Z-planning.jsonl", listenerOf([]), 50);
  factory.followLog("todo-cli", "add-tags", "20261201T101500Z-planning.jsonl", listenerOf([]));

  expect(logs.opened).toEqual([
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?follow=true&name=20261201T101500Z-planning.jsonl&tail=50",
    "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?follow=true&name=20261201T101500Z-planning.jsonl",
  ]);
});

it("should read the activity of a project", async () => {
  const entry = { task: "add-tags", title: "Add tags", entry: { kind: "history", at: "2026-12-01T10:15:00Z", phase: "backlog", event: "created", from: "backlog", to: "backlog", note: null } };
  const server = stubServer([answer(200, { entries: [entry] })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const activity = await factory.activity("todo-cli");

  expect(activity).toEqual({
    entries: [{ task: "add-tags", title: "Add tags", entry: { kind: "history", at: "2026-12-01T10:15:00Z", phase: "backlog", event: "created", from: "backlog", to: "backlog" } }],
    earlierFrom: undefined,
  });
  expect(server.requests).toEqual([{ method: "GET", url: "http://lab:7777/api/v1/projects/todo-cli/activity", body: undefined }]);
});

it("should ask for the activity before a time and up to a limit", async () => {
  const server = stubServer([answer(200, { entries: [] })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.activity("todo-cli", { before: "2026-12-01T10:15:00Z", limit: 20 });

  expect(server.requests.map((request) => request.url)).toEqual([
    "http://lab:7777/api/v1/projects/todo-cli/activity?before=2026-12-01T10%3A15%3A00Z&limit=20",
  ]);
});

it("should read the archive of a project", async () => {
  const archive = { tasks: [], counts: { all: 0, merged: 0, closed: 0, cancelled: 0 }, more: false };
  const server = stubServer([answer(200, archive), answer(200, archive)]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const first = await factory.archive("todo-cli");
  await factory.archive("todo-cli", { search: "sync up", outcome: "cancelled", offset: 50, limit: 50 });

  expect(first).toEqual(archive);
  expect(server.requests.map((request) => request.url)).toEqual([
    "http://lab:7777/api/v1/projects/todo-cli/archive",
    "http://lab:7777/api/v1/projects/todo-cli/archive?search=sync+up&outcome=cancelled&offset=50&limit=50",
  ]);
});

it("should read the archive sorted", async () => {
  const server = stubServer([answer(200, { tasks: [], counts: { all: 0, merged: 0, closed: 0, cancelled: 0 }, more: false })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  await factory.archive("todo-cli", { sort: "cost" });

  expect(server.requests.map((request) => request.url)).toEqual(["http://lab:7777/api/v1/projects/todo-cli/archive?sort=cost"]);
});

it("should read the archive stats of a project", async () => {
  const stats = {
    tasks_merged: 2,
    spent_usd: 12.5,
    median_agent_seconds: 600,
    median_cost_usd: null,
    cost_by_phase: { planning: 2.5, building: 10, verification: 0, publishing: 0, review: 0 },
  };
  const server = stubServer([answer(200, stats)]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const read = await factory.archiveStats("todo-cli");

  expect(read).toEqual({
    tasks_merged: 2,
    spent_usd: 12.5,
    median_agent_seconds: 600,
    cost_by_phase: { planning: 2.5, building: 10, verification: 0, publishing: 0, review: 0 },
  });
  expect(server.requests.map((request) => request.url)).toEqual(["http://lab:7777/api/v1/projects/todo-cli/archive/stats"]);
});

it("should read on the board what the app does not know as unknown, and a review wait it does not know as none", async () => {
  const triaged = {
    ...wireTask("add-tags"),
    phase: "triage",
    waits_on: "committee",
    plan_gap: { from: "triage", reason: null },
    route: { kind: "bot", reasons: [], set_by_person: false },
    waiting_for: "coffee",
    pull_request_status: { state: "draft", review: "commented", up_to_date: true, checks: [{ name: "lint", result: "neutral" }] },
  };
  const server = stubServer([answer(200, [wireBoard([triaged])])]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const listed = await factory.board();

  expect(listed).toEqual([
    board([
      {
        ...task("add-tags"),
        phase: "unknown",
        waits_on: "unknown",
        plan_gap: { from: "unknown" },
        route: { kind: "unknown", reasons: [], set_by_person: false },
        pull_request_status: { state: "unknown", review: "unknown", up_to_date: true, checks: [{ name: "lint", result: "unknown" }] },
      },
    ]),
  ]);
});

it("should read in a task what the app does not know as unknown, leave out a recommendation and a timeline entry it does not know", async () => {
  const server = stubServer([
    answer(200, wireTask("add-tags")),
    answer(200, {
      slug: "add-tags",
      open: 0,
      questions: [{ id: "q1", phase: "triage", question: "Which?", context: null, options: [], recommendation: "Both", status: "deferred", answer: null }],
    }),
    answer(200, {
      slug: "add-tags",
      open: 0,
      findings: [{ id: "f1", severity: "info", category: "security", location: "src/a.rs", summary: "Odd", status: "snoozed", risk: null, recommendation: "ask" }],
    }),
    answer(200, [{ at: "2026-12-01T10:00:00+00:00", event: "triaged", from: "triage", to: "backlog", note: null }]),
    answer(200, { slug: "add-tags", files: [] }),
    answer(200, {
      slug: "add-tags",
      entries: [
        { kind: "note", at: "2026-12-01T10:10:00+00:00", text: "a newer server's entry" },
        { kind: "session", at: "2026-12-01T10:15:00+00:00", phase: "triage", log: "triage.jsonl", ended: "the agent ended", seconds: 75, outcome: "partial" },
      ],
    }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const detail = await factory.task("todo-cli", "add-tags");

  expect(detail).toEqual({
    task: task("add-tags"),
    questions: [{ id: "q1", phase: "unknown", question: "Which?", options: [], recommendation: "Both", status: "unknown" }],
    findings: [{ id: "f1", severity: "unknown", category: "unknown", location: "src/a.rs", summary: "Odd", status: "unknown" }],
    history: [{ at: "2026-12-01T10:00:00+00:00", event: "triaged", from: "unknown", to: "backlog" }],
    plan_files: [],
    sessions: [{ at: "2026-12-01T10:15:00+00:00", phase: "unknown", log: "triage.jsonl", ended: "the agent ended", seconds: 75, outcome: "unknown" }],
    attachments: [],
  });
});

it("should leave out of the timeline and the activity the entries of a kind the app does not know", async () => {
  const created = { kind: "history", at: "2026-12-01T10:00:00Z", phase: "backlog", event: "created", from: "backlog", to: "backlog", note: null };
  const noted = { kind: "note", at: "2026-12-01T10:10:00Z", text: "a newer server's entry" };
  const server = stubServer([
    answer(200, { slug: "add-tags", entries: [created, noted] }),
    answer(200, { entries: [{ task: "add-tags", title: null, entry: noted }, { task: "add-tags", title: null, entry: created }] }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const read = [await factory.timeline("todo-cli", "add-tags"), await factory.activity("todo-cli")];

  const kept = { kind: "history", at: "2026-12-01T10:00:00Z", phase: "backlog", event: "created", from: "backlog", to: "backlog" };
  expect(read).toEqual([[kept], { entries: [{ task: "add-tags", entry: kept }], earlierFrom: undefined }]);
});

it("should say where earlier activity starts from the page the server sent, an entry of a kind the app does not know included", async () => {
  const edited = (minute: number) => ({
    task: "add-tags",
    title: null,
    entry: { kind: "history", at: `2026-12-01T10:${String(59 - minute).padStart(2, "0")}:00Z`, phase: "backlog", event: "edited", from: "backlog", to: "backlog", note: null },
  });
  const noted = (at: string) => ({ task: "add-tags", title: null, entry: { kind: "note", at, text: "a newer server's entry" } });
  const known = Array.from({ length: 29 }, (_, minute) => edited(minute));
  const server = stubServer([answer(200, { entries: [...known.slice(0, 10), noted("2026-12-01T10:49:30Z"), ...known.slice(10)] }), answer(200, { entries: [...known, noted("2026-12-01T10:00:00Z")] })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const pages = [await factory.activity("todo-cli", { limit: 30 }), await factory.activity("todo-cli", { limit: 30 })];

  const read = known.map((each) => ({ task: each.task, entry: { kind: "history", at: each.entry.at, phase: "backlog", event: "edited", from: "backlog", to: "backlog" } }));
  expect(pages).toEqual([
    { entries: read, earlierFrom: "2026-12-01T10:31:00Z" },
    { entries: read, earlierFrom: "2026-12-01T10:00:00Z" },
  ]);
});

it("should still fail a timeline entry of a known kind the app cannot read", async () => {
  const server = stubServer([answer(200, { slug: "add-tags", entries: [{ kind: "gate", at: "2026-12-01T10:00:00Z", phase: "building", passed: "yes", checks: [] }] })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = await failure(factory.timeline("todo-cli", "add-tags"));

  expect(failed).toEqual(
    new Error(
      "the factory server answered GET /api/v1/projects/todo-cli/tasks/add-tags/timeline with a body the app cannot read " +
        "(entries[0].passed: Invalid input: expected boolean, received string). Is the app as recent as the server?",
    ),
  );
});

it("should read an archive outcome, a usage window status and comment kinds the app does not know as unknown", async () => {
  const archived = {
    slug: "add-tags",
    number: 3,
    title: null,
    description: "Add tags",
    outcome: "superseded",
    pull_request_url: null,
    closed_at: "2026-12-01T10:00:00Z",
    cost_usd: 1,
    agent_seconds: 60,
  };
  const comment = {
    id: "c1",
    kind: "suggestion",
    author: "ana",
    bot: false,
    path: null,
    line: null,
    body: "Rename it",
    created_at: "2026-12-01T10:00:00Z",
    outcome: { kind: "deferred", note: "Later", finding: null, question: null, follow_up: null },
  };
  const window = { percent: 40, resets_at: "2026-12-01T15:00:00Z", status: "throttled" };
  const server = stubServer([
    answer(200, { tasks: [archived], counts: { all: 1, merged: 0, closed: 0, cancelled: 0 }, more: false }),
    answer(200, { max_agents: 2, running: [], queue: [], usage_limit_resets_at: null, claude_usage: { as_of: null, five_hour: window, seven_day: null } }),
    answer(200, { comments: [comment] }),
  ]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const read = [(await factory.archive("todo-cli")).tasks, await factory.scheduler(), await factory.comments("todo-cli", "add-tags")];

  expect(read).toEqual([
    [{ slug: "add-tags", number: 3, description: "Add tags", outcome: "unknown", closed_at: "2026-12-01T10:00:00Z", cost_usd: 1, agent_seconds: 60 }],
    { max_agents: 2, running: [], queue: [], claude_usage: { five_hour: { percent: 40, resets_at: "2026-12-01T15:00:00Z", status: "unknown" } } },
    [{ id: "c1", kind: "unknown", author: "ana", bot: false, body: "Rename it", created_at: "2026-12-01T10:00:00Z", outcome: { kind: "unknown", note: "Later" } }],
  ]);
});

it("should fail and close when the log stream errors", async () => {
  const logs = fakeLogStream();
  const server = stubServer([answer(404, { error: "log 'gone.jsonl' not found for task 'add-tags'", code: "log-not-found" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents(), logs.open);
  const heard: string[] = [];

  factory.followLog("todo-cli", "add-tags", "gone.jsonl", listenerOf(heard));
  logs.fail();
  await vi.waitFor(() => expect(heard).toEqual(["fail log 'gone.jsonl' not found for task 'add-tags'"]));

  expect(logs.closed).toEqual(1);
  expect(server.requests).toEqual([{ method: "GET", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?name=gone.jsonl", body: undefined }]);
});

it("should fail when the log stream breaks off a log the server still has", async () => {
  const logs = fakeLogStream();
  const server = stubServer([answer(200, { slug: "add-tags", name: "20261201T101500Z-planning.jsonl", content: "one\ntwo\n" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents(), logs.open);
  const heard: string[] = [];

  factory.followLog("todo-cli", "add-tags", "20261201T101500Z-planning.jsonl", listenerOf(heard));
  logs.say("one");
  logs.fail();
  await vi.waitFor(() => expect(heard).toEqual(["line one", "fail the factory server at http://lab:7777 stopped sending the log"]));

  expect(logs.closed).toEqual(1);
  expect(server.requests).toEqual([
    { method: "GET", url: "http://lab:7777/api/v1/projects/todo-cli/tasks/add-tags/logs?name=20261201T101500Z-planning.jsonl", body: undefined },
  ]);
});

it("should fail to close with the server's refusal and its code", async () => {
  const said = "the pull request of 'add-tags' is not merged; merge it first, or drop the task with `factory cancel add-tags`";
  const server = stubServer([answer(409, { error: said, code: "pull-request-not-merged" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const refused = await failure(factory.close("todo-cli", "add-tags"));

  expect(refused).toEqual(new Refusal(said, "pull-request-not-merged"));
  expect((refused as Refusal).code).toEqual("pull-request-not-merged");
});

it("should fail with the server's words alone if the app has none for the refusal", async () => {
  const server = stubServer([answer(409, { error: "`build` is not legal for a task in backlog", code: "illegal-move" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const refused = await failure(factory.build("todo-cli", "add-tags"));

  expect(refused).toEqual(new Refusal("`build` is not legal for a task in backlog"));
  expect((refused as Refusal).code).toEqual(undefined);
});

it("should fail if the server does not answer", async () => {
  const factory = createHttpFactory(SERVER, () => Promise.reject(new TypeError("Failed to fetch")), noEvents());

  const failed = await failure(factory.board());

  expect(failed).toEqual(
    new Error("the factory server at http://lab:7777 does not answer. Is `factory serve` running there? Its address is in Settings."),
  );
});

it("should fail if what answers is not the factory server", async () => {
  const server = stubServer([new Response("<html>Bad gateway</html>", { status: 502 })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = await failure(factory.board());

  expect(failed).toEqual(new Error("the factory server answered 502 without saying why"));
});

it("should fail if what answers well is not the factory server", async () => {
  const server = stubServer([new Response("<html>Some other site</html>", { status: 200 })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = await failure(factory.board());

  expect(failed).toEqual(new Error("what answers at http://lab:7777 is not a factory server. Its address is in Settings."));
});

it("should fail with where the body is not what the server sends", async () => {
  const parked: unknown = { ...wireTask("add-tags"), phase: 7 };
  const ungated: unknown = { ...wireTask("add-due-dates"), failed_gates: null };
  const server = stubServer([answer(200, [{ ...wireBoard([]), tasks: [parked, ungated] }])]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = await failure(factory.board());

  expect(failed).toEqual(
    new Error(
      "the factory server answered GET /api/v1/tasks with a body the app cannot read " +
        "([0].tasks[0].phase: Invalid input: expected string, received number; " +
        "[0].tasks[1].failed_gates: Invalid input: expected number, received null). Is the app as recent as the server?",
    ),
  );
});

it("should fail with the server's status if its refusal is not what the server sends", async () => {
  const server = stubServer([answer(409, { error: 42, code: "illegal-move" })]);
  const factory = createHttpFactory(SERVER, server.fetch, noEvents());

  const failed = await failure(factory.build("todo-cli", "add-tags"));

  expect(failed).toEqual(new Error("the factory server answered 409 without saying why"));
});

it("should reload the board when the server says something changed", async () => {
  const server = stubServer([answer(200, [wireBoard([])]), answer(200, [wireBoard([wireTask("add-tags")])])]);
  const stream = fakeStream();
  const factory = createHttpFactory(SERVER, server.fetch, createServerEvents(SERVER, stream.open));
  const seen: ProjectBoard[][] = [];
  const reload = async () => seen.push(await factory.board());
  const reloads: Promise<number>[] = [];

  await reload();
  const stop = factory.onChange(() => reloads.push(reload()));
  stream.say({ project: "todo-cli", task: "add-tags", kind: "changed" });
  await Promise.all(reloads);
  stop();

  expect(seen).toEqual([[board([])], [board([task("add-tags")])]]);
  expect(stream.opened).toEqual(["http://lab:7777/api/v1/events"]);
  expect(stream.closed).toEqual(1);
});

it("should reload when the event stream connects, for what it did not hear", () => {
  const stream = fakeStream();
  const factory = createHttpFactory(SERVER, stubServer([]).fetch, createServerEvents(SERVER, stream.open));
  let reloads = 0;

  factory.onChange(() => (reloads += 1));
  stream.connect();
  stream.connect();

  expect(reloads).toEqual(2);
});

interface SentRequest {
  method: string;
  url: string;
  body: unknown;
}

function answer(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

/** A `fetch` that gives these answers in order and keeps what it was sent. */
function stubServer(answers: Answer[]) {
  const requests: SentRequest[] = [];
  const headers: unknown[] = [];
  const signals: (AbortSignal | null | undefined)[] = [];
  const left = [...answers];
  const fetch: typeof globalThis.fetch = async (input, init) => {
    requests.push({
      method: init?.method ?? "GET",
      url: input instanceof Request ? input.url : String(input),
      body: typeof init?.body === "string" ? JSON.parse(init.body) : (init?.body ?? undefined),
    });
    headers.push(init?.headers);
    signals.push(init?.signal);
    const next = left.shift();
    if (!next) {
      throw new Error(`no answer left for ${input instanceof Request ? input.url : String(input)}`);
    }
    if (next === "hangs") {
      return hangsUntilAborted(init?.signal);
    }
    if (next === "stalls") {
      return stallsUntilAborted(init?.signal);
    }
    return typeof next === "function" ? next() : next;
  };
  return { fetch, requests, headers, signals };
}

/** What a stub server gives: an answer, none ever (until the request is
 * abandoned), headers and a body that never ends (until then), or an
 * answer once the test lets it. */
type Answer = Response | "hangs" | "stalls" | (() => Promise<Response>);

function stallsUntilAborted(signal: AbortSignal | null | undefined): Promise<Response> {
  const body = new ReadableStream<Uint8Array>({
    start: (controller) => {
      controller.enqueue(new TextEncoder().encode('[{"name": "todo-cli"'));
      signal?.addEventListener("abort", () => controller.error(new DOMException("aborted", "AbortError")));
    },
  });
  return Promise.resolve(new Response(body, { status: 200, headers: { "content-type": "application/json" } }));
}

function hangsUntilAborted(signal: AbortSignal | null | undefined): Promise<Response> {
  return new Promise((_resolve, reject) => {
    signal?.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError")));
  });
}

function noEvents(): ServerEvents {
  return { subscribe: () => () => {} };
}

/** An event stream a test speaks through, in the place of `EventSource`. */
function fakeStream() {
  const streams: EventStream[] = [];
  const state = { opened: [] as string[], closed: 0 };
  return Object.assign(state, {
    open: (url: string): EventStream => {
      state.opened.push(url);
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

/** A log stream a test speaks through, in the place of `EventSource`. */
function fakeLogStream() {
  const streams: { stream: LogStream; ends: (() => void)[] }[] = [];
  const state = { opened: [] as string[], closed: 0 };
  const last = () => streams[streams.length - 1];
  return Object.assign(state, {
    open: (url: string): LogStream => {
      state.opened.push(url);
      const ends: (() => void)[] = [];
      const stream: LogStream = {
        onmessage: null,
        onerror: null,
        addEventListener: (_type, listener) => ends.push(listener),
        close: () => {
          state.closed += 1;
        },
      };
      streams.push({ stream, ends });
      return stream;
    },
    say: (data: string) => last()?.stream.onmessage?.({ data }),
    end: () => last()?.ends.forEach((listener) => listener()),
    fail: () => last()?.stream.onerror?.(),
  });
}

function listenerOf(heard: string[]) {
  return {
    line: (text: string) => heard.push(`line ${text}`),
    end: () => heard.push("end"),
    fail: (message: string) => heard.push(`fail ${message}`),
  };
}

async function failure(work: Promise<unknown>): Promise<unknown> {
  return work.then(
    () => new Error("it went through"),
    (error: unknown) => error,
  );
}

/** What the server sends for `schema`, with the fields the app does not read. */
type WireJson<S extends z.ZodType> = z.input<S> & Record<string, unknown>;

/** A project as the server sends it. */
function wireBoard(tasks: WireJson<typeof WireTask>[]): WireJson<typeof WireProjectBoard> {
  return { name: "todo-cli", repository: "/home/lab/todo-cli", readiness: READY, tasks, error: null };
}

/** The same project as the app reads it. */
function board(tasks: Task[]): ProjectBoard {
  return { name: "todo-cli", repository: "/home/lab/todo-cli", tasks, readiness: READY };
}

/** A task in backlog as the server sends it, word for word: what it does
 * not know yet is null, and it says more than the app reads. */
function wireTask(slug: string): WireJson<typeof WireTask> {
  return {
    slug,
    number: null,
    title: null,
    title_pending: false,
    auto_build: false,
    description: "Add tags",
    phase: "backlog",
    blocked: null,
    failed_gates: 0,
    round_cap: null,
    reported: null,
    pull_request_url: null,
    worktree: null,
    branch: null,
    waits_on: "human",
    agent_running: false,
    agent_started_at: null,
    phase_clock: null,
    plan_gap: null,
    open_questions: 0,
    findings_awaiting_decision: 0,
    plan_progress: null,
    archived: false,
    note: null,
    comment: null,
    failed_checks: null,
    problem: null,
    next_steps: [`factory plan ${slug}`],
    updated_at: "2026-12-01T10:00:00+00:00",
    revise_rounds: 0,
    comments_waiting: 0,
    pull_request_status: null,
    changes: null,
    current_log: null,
    cost_usd: 0.0,
  };
}

/** The same task as the app reads it: what the server sent null is left
 * out, and so is what the app does not read. */
function task(slug: string): Task {
  return {
    slug,
    title_pending: false,
    auto_build: false,
    description: "Add tags",
    phase: "backlog",
    failed_gates: 0,
    waits_on: "human",
    agent_running: false,
    open_questions: 0,
    findings_awaiting_decision: 0,
    archived: false,
    updated_at: "2026-12-01T10:00:00+00:00",
    comments_waiting: 0,
    cost_usd: 0,
  };
}
