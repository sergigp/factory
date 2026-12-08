import { expect, it } from "vitest";
import type { SchedulerStatus } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS } from "../test-support/fake-board";
import { aTask } from "../test-support/task-builder";
import { needOf } from "./need";
import { queueEntry } from "./queue-entry";
import { schedulerLine, statusOf } from "./task-status";
import { isWaitingOnYou, needWaitsOnYou } from "./waiting-on-you";

const NOW = new Date("2026-12-04T12:00:00Z");
/** When the usage limit resets: today at 19:30, local time. */
const RESETS_TODAY = new Date(2026, 11, 4, 19, 30).toISOString();

it("should add the phase time to an agent's status line", () => {
  const started = aTask({
    phase: "building",
    agent_running: true,
    phase_clock: { seconds: 0, since: "2026-12-04T11:37:00Z" },
  });
  const unknown = aTask({ phase: "building", agent_running: true });

  expect([
    statusOf(started, READY, NOW).text,
    statusOf(unknown, READY, NOW).text,
  ]).toEqual(["Agent is building · 23 m", "Agent is building"]);
});

it("should leave the times out if they are not valid times", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [{ project: "todo-cli", task: "a-task", log: undefined }],
    queue: [],
    usage_limit_resets_at: undefined,
  };
  const garbled = aTask({
    phase: "building",
    agent_running: true,
    phase_clock: { seconds: 0, since: "not a time" },
    agent_started_at: "not a time",
  });

  expect([
    statusOf(garbled, READY, NOW).text,
    schedulerLine(status, "todo-cli", "a-task", garbled, NOW),
  ]).toEqual([
    "Agent is building",
    { text: "An agent is at work.", danger: false },
  ]);
});

it("should say a queued task's place in the queue", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      {
        project: "todo-cli",
        task: "add-due-dates",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: undefined,
      },
      {
        project: "todo-cli",
        task: "export-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: undefined,
      },
      { project: "yarrtube", task: "fix-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined },
    ],
    usage_limit_resets_at: undefined,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = aTask({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([
    need,
    statusOf(waiting, READY, NOW, queued).text,
    needWaitsOnYou(need),
  ]).toEqual(["queued", "Waiting for an agent: 2 of 3 in the queue", false]);
});

it("should say a queued task in the neutral tone", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      { project: "todo-cli", task: "add-due-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined },
      { project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined },
    ],
    usage_limit_resets_at: undefined,
  };
  const waiting = aTask({ slug: "export-json", phase: "building" });

  expect(statusOf(waiting, READY, NOW, queueEntry(status, "todo-cli", "export-json"))).toEqual({
    text: "Waiting for an agent: 2 of 2 in the queue",
    tone: "neutral",
  });
});

it("should say a paused task waits for the scheduler", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      { project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: true, problem: undefined },
    ],
    usage_limit_resets_at: undefined,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = aTask({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([
    need,
    statusOf(waiting, READY, NOW, queued).text,
    needWaitsOnYou(need),
  ]).toEqual(["paused", "Waiting: the scheduler is paused", false]);
});

it("should say a task waits for the usage limit to reset", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined }],
    usage_limit_resets_at: RESETS_TODAY,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = aTask({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([need, statusOf(waiting, READY, NOW, queued), needWaitsOnYou(need), isWaitingOnYou(waiting, status, "todo-cli")]).toEqual([
    "limited",
    { text: "Waiting: the Claude usage limit resets at 19:30", tone: "neutral" },
    false,
    false,
  ]);
});

it("should leave a queued task with a problem idle and waiting on you", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      {
        project: "todo-cli",
        task: "export-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: "task 'export-json' has no worktree to work in",
      },
    ],
    usage_limit_resets_at: undefined,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const stuck = aTask({
    slug: "export-json",
    phase: "building",
    problem: "task 'export-json' has no worktree to work in",
  });
  const need = needOf(stuck, READY, queued);

  expect([
    need,
    needWaitsOnYou(need),
    statusOf(stuck, READY, NOW, queued).text,
  ]).toEqual([
    "agent-idle",
    true,
    "Waiting on you: task 'export-json' has no worktree to work in",
  ]);
});

it("should say the project is not ready in the status line", () => {
  expect(statusOf(aTask({ phase: "planning" }), WITHOUT_PLAYBOOKS, NOW)).toEqual(
    { text: "Waiting on you: the project is not ready", tone: "human" },
  );
});

it("should say the problem of an idle task in its status line", () => {
  const nowhere = aTask({
    phase: "building",
    problem: "task 'add-due-dates' has no worktree to work in",
  });

  expect(statusOf(nowhere, READY, NOW)).toEqual({
    text: "Waiting on you: task 'add-due-dates' has no worktree to work in",
    tone: "human",
  });
});

it("should say the status of review needs", () => {
  const tasks = [
    aTask({ phase: "review", waiting_for: "checks" }),
    aTask({ phase: "review", waiting_for: "mergeability" }),
    aTask({ phase: "review" }),
    aTask({ phase: "review", waiting_for: "approval" }),
    aTask({ phase: "merging" }),
    aTask({ phase: "revise", agent_running: true }),
  ];

  expect(tasks.map((each) => statusOf(each, READY, NOW))).toEqual([
    { text: "In review: waiting for CI", tone: "neutral" },
    { text: "In review: waiting for GitHub to check for conflicts", tone: "neutral" },
    { text: "In review: the factory watches the pull request", tone: "neutral" },
    { text: "Waiting on you: approve the pull request", tone: "human" },
    { text: "Merging the pull request", tone: "neutral" },
    { text: "Agent is revising the pull request", tone: "agent" },
  ]);
});

it("should say why no agent started from the scheduler", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [{ project: "todo-cli", task: "add-tags", log: undefined }],
    queue: [
      {
        project: "todo-cli",
        task: "add-due-dates",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem:
          "cannot run 'add-due-dates': no playbook declared for planning",
      },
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

  const lines = [
    "add-due-dates",
    "export-json",
    "shell-completions",
    "add-tags",
    "archive-done",
  ].map((slug) => schedulerLine(status, "todo-cli", slug, aTask({ slug }), NOW));

  expect(lines).toEqual([
    {
      text: "No agent started: cannot run 'add-due-dates': no playbook declared for planning",
      danger: true,
    },
    { text: "Waiting for an agent: 2 of 3 in the queue.", danger: false },
    { text: "Waiting: the scheduler is paused.", danger: false },
    { text: "An agent is at work.", danger: false },
    undefined,
  ]);
});

it("should say in the scheduler line that the task waits for the usage limit", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined }],
    usage_limit_resets_at: RESETS_TODAY,
  };

  expect(schedulerLine(status, "todo-cli", "export-json", aTask({ slug: "export-json" }), NOW)).toEqual({
    text: "Waiting: the Claude usage limit resets at 19:30.",
    danger: false,
  });
});
