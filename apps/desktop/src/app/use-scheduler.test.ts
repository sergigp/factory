import { cleanup, renderHook } from "@testing-library/react";
import { expect, it, onTestFinished, vi } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import type { FakeFactoryOptions } from "../api/fake-factory";
import type { FakeTask } from "../api/fake-task";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask, aSession } from "../test-support/fake-task-builder";
import { withFactory } from "../test-support/render-with-factory";
import { useScheduler } from "./use-scheduler";
import { WATCH_EVERY_MS } from "./use-watched";

/** Long enough for the fake to answer a read. */
const ANSWERED = 200;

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
