import { cleanup, renderHook, waitFor } from "@testing-library/react";
import { expect, it, onTestFinished, vi } from "vitest";
import type { PlanFile, ProjectBoard, SchedulerStatus, TaskDetail } from "../api/factory";
import type { FakeFactoryOptions } from "../api/fake-factory";
import type { FakeTask } from "../api/fake-task";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask, aSession } from "../test-support/fake-task-builder";
import { withFactory } from "../test-support/render-with-factory";
import { startPlanning } from "./moves";
import { useBoard, useScheduler, useTaskDetail, WATCH_EVERY_MS, type Loaded } from "./useBoard";

/** Long enough for the fake to answer a read. */
const ANSWERED = 200;

it("should load the board", async () => {
  const names = ["todo-cli", "yarrtube", "dotfiles"];
  startNewFake(onTheBoard(...names.map((name) => aFakeProject([], { name }))));
  const { result } = renderHook(() => useBoard(), { wrapper: withFactory() });
  const first = result.current;

  await waitFor(() => expect(result.current.status).toEqual("loaded"));

  expect([first, projectNames(result.current)]).toEqual([{ status: "loading" }, names]);
});

it("should load the board again when the factory changes", async () => {
  startNewFake(onTheBoard(aFakeProject([aFakeTask({ slug: "archive-done-todos", phase: "backlog" })])));
  const { result } = renderHook(() => useBoard(), { wrapper: withFactory() });
  await waitFor(() => expect(result.current.status).toEqual("loaded"));

  await startPlanning(theFake(), "todo-cli", "archive-done-todos");

  await waitFor(() => expect(phaseOf(result.current, "archive-done-todos")).toEqual("planning"));
});

it("should fail to load the board if the factory refuses", async () => {
  startNewFake({ ...onTheBoard(aFakeProject()), failing: { board: new Error("the factory server at http://lab:7777 does not answer") } });

  const { result } = renderHook(() => useBoard(), { wrapper: withFactory() });

  await waitFor(() =>
    expect(result.current).toEqual({ status: "failed", message: "the factory server at http://lab:7777 does not answer" }),
  );
});

it("should load a task with its detail", async () => {
  startNewFake(onTheBoard(aFakeProject([aPlannedTask("add-due-dates", "ready-to-build", 4)])));
  const { result } = renderHook(() => useTaskDetail("todo-cli", "add-due-dates"), { wrapper: withFactory() });

  await waitFor(() => expect(result.current.status).toEqual("loaded"));

  expect(detailSummary(result.current)).toEqual("add-due-dates ready-to-build plan files=4");
});

it("should show loading, not the task before, when asked for another task", async () => {
  startNewFake(onTheBoard(aFakeProject([aPlannedTask("add-due-dates", "ready-to-build", 4), aPlannedTask("priority-levels", "verification", 3)])));
  const { result, rerender } = renderHook(({ slug }) => useTaskDetail("todo-cli", slug), {
    initialProps: { slug: "add-due-dates" },
    wrapper: withFactory(),
  });
  await waitFor(() => expect(result.current.status).toEqual("loaded"));

  rerender({ slug: "priority-levels" });
  const switched = result.current;
  await waitFor(() => expect(result.current.status).toEqual("loaded"));

  expect([switched, detailSummary(result.current)]).toEqual([{ status: "loading" }, "priority-levels verification plan files=3"]);
});

it("should fail to load a task that is not there", async () => {
  startNewFake(onTheBoard(aFakeProject()));
  const { result } = renderHook(() => useTaskDetail("todo-cli", "no-such-task"), { wrapper: withFactory() });

  await waitFor(() => expect(result.current).toEqual({ status: "failed", message: "task 'no-such-task' not found" }));
});

it("should read the board again every 5 seconds while an agent builds", async () => {
  startNewFake(onTheBoard(aFakeProject([aBuildingTask("export-list-as-json")])));
  onFakeTime();
  const reads = readsFromNow("board");
  renderHook(() => useBoard(), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);

  await vi.advanceTimersByTimeAsync(2 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual(Array(3).fill({ verb: "board", args: [] }));
});

it("should stop reading the board on a timer once no agent builds", async () => {
  startNewFake(onTheBoard(aFakeProject([aBuildingTask("export-list-as-json")])));
  onFakeTime();
  renderHook(() => useBoard(), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);
  const cancelled = theFake().cancel("todo-cli", "export-list-as-json", true);
  await vi.advanceTimersByTimeAsync(2 * ANSWERED);
  await cancelled;
  const reads = readsFromNow("board");

  await vi.advanceTimersByTimeAsync(3 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual([]);
});

it("should keep reading the board every 5 seconds after one read fails while an agent builds", async () => {
  startNewFake(onTheBoard(aFakeProject([aBuildingTask("export-list-as-json")])));
  onFakeTime();
  renderHook(() => useBoard(), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);
  theFake().refuse("board", new Error("the factory server at http://lab:7777 does not answer"));
  const reads = readsFromNow("board");

  await vi.advanceTimersByTimeAsync(2 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual(Array(2).fill({ verb: "board", args: [] }));
});

it("should read a task again every 5 seconds while its agent runs", async () => {
  startNewFake(onTheBoard(aFakeProject([aBuildingTask("export-list-as-json")])));
  onFakeTime();
  const reads = readsFromNow("task");
  renderHook(() => useTaskDetail("todo-cli", "export-list-as-json"), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);

  await vi.advanceTimersByTimeAsync(2 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual(Array(3).fill({ verb: "task", args: ["todo-cli", "export-list-as-json"] }));
});

it("should read the scheduler again every 5 seconds while an agent is at work", async () => {
  startNewFake({ ...onTheBoard(aFakeProject([aBuildingTask("export-list-as-json")])), scheduler: schedulerRunning([{ project: "todo-cli", task: "export-list-as-json", log: undefined }]) });
  onFakeTime();
  const reads = readsFromNow("scheduler");
  renderHook(() => useScheduler(), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);

  await vi.advanceTimersByTimeAsync(2 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual(Array(3).fill({ verb: "scheduler", args: [] }));
});

it("should not read the scheduler on a timer while no agent is at work", async () => {
  startNewFake({ ...onTheBoard(aFakeProject()), scheduler: schedulerRunning([]) });
  onFakeTime();
  const reads = readsFromNow("scheduler");
  renderHook(() => useScheduler(), { wrapper: withFactory() });
  await vi.advanceTimersByTimeAsync(ANSWERED);

  await vi.advanceTimersByTimeAsync(3 * (WATCH_EVERY_MS + ANSWERED));

  expect(reads()).toEqual([{ verb: "scheduler", args: [] }]);
});

/** The fake's options for a board of `projects`, at `TEST_NOW`. */
function onTheBoard(...projects: ReturnType<typeof aFakeProject>[]): FakeFactoryOptions {
  return { projects, clock: fakeClock(TEST_NOW) };
}

/** A task whose plan, of `files` files, is done, in `phase`. */
function aPlannedTask(slug: string, phase: "ready-to-build" | "verification", files: number): FakeTask {
  const plan = `openspec/changes/${slug}`;
  const plan_files: PlanFile[] = Array.from({ length: files }, (_, index) => ({ path: `${plan}/file-${index}.md`, markdown: "# A file" }));
  return aFakeTask({ slug, phase, plan }, { asked: true, plan_files });
}

/** A task whose agent is at work building it. */
function aBuildingTask(slug: string): FakeTask {
  return aFakeTask(
    { slug, phase: "building", agent_running: true, plan: `openspec/changes/${slug}` },
    { asked: true, sessions: [aSession({ phase: "building", log: "logs/20261209T114600-building.jsonl", ended: undefined, seconds: undefined, outcome: undefined })] },
  );
}

/** The scheduler with these agents at work and nobody waiting. */
function schedulerRunning(running: SchedulerStatus["running"]): SchedulerStatus {
  return { max_agents: 2, running, queue: [], usage_limit_resets_at: undefined, claude_usage: undefined };
}

/** The timers are the test's own until it ends (the reads are on
 * intervals); what is mounted is unmounted first, so no timer it set
 * outlives the test. */
function onFakeTime() {
  vi.useFakeTimers();
  onTestFinished(() => {
    cleanup();
    vi.useRealTimers();
  });
}

/** The calls of `verb` the fake receives from now on, as they stand when asked. */
function readsFromNow(verb: "board" | "task" | "scheduler") {
  const before = theFake().calls(verb).length;
  return () => theFake().calls(verb).slice(before);
}

function projectNames(board: Loaded<ProjectBoard[]>): string[] {
  return board.status === "loaded" ? board.value.map((project) => project.name) : [];
}

function phaseOf(board: Loaded<ProjectBoard[]>, slug: string): string | undefined {
  return board.status === "loaded"
    ? board.value.flatMap((project) => project.tasks).find((task) => task.slug === slug)?.phase
    : undefined;
}

function detailSummary(detail: Loaded<TaskDetail>): string {
  return detail.status === "loaded"
    ? `${detail.value.task.slug} ${detail.value.task.phase} plan files=${detail.value.plan_files.length}`
    : detail.status;
}
