import { expect, it } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { isWaitingOnYou } from "./waiting-on-you";

it("should not count a queued or paused task as waiting on you, unless the scheduler is not known", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      {
        project: "todo-cli",
        task: "export-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: undefined,
      },
      {
        project: "todo-cli",
        task: "shell-completions",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: true,
        problem: undefined,
      },
    ],
    usage_limit_resets_at: undefined,
  };
  const queued = aTask({ slug: "export-json", phase: "building" });
  const paused = aTask({ slug: "shell-completions", phase: "building" });

  expect([
    isWaitingOnYou(queued, status, "todo-cli"),
    isWaitingOnYou(paused, status, "todo-cli"),
    isWaitingOnYou(queued, status, "yarrtube"),
    isWaitingOnYou(queued, undefined, "todo-cli"),
  ]).toEqual([false, false, true, true]);
});
