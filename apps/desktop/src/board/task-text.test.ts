import { expect, it } from "vitest";
import type {
  AgentSession,
  HistoryEntry,
  Phase,
  SchedulerStatus,
  Task,
} from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS } from "../test-support/fake-board";
import {
  endedLabel,
  historyLine,
  historySentence,
  inProgressSummary,
  isWaitingOnYou,
  moveTone,
  needOf,
  needWaitsOnYou,
  nextWaiting,
  phaseEnteredAt,
  queueEntry,
  queueLabel,
  schedulerLine,
  sessionRow,
  sessionSentence,
  slugAndBranch,
  statusOf,
  taskHeading,
  type Need,
} from "./task-text";

const NOW = new Date("2026-12-04T12:00:00Z");
/** When the usage limit resets: today at 19:30, local time. */
const RESETS_TODAY = new Date(2026, 11, 4, 19, 30).toISOString();

it("should name the queue button with how many tasks wait, or alone when unknown", () => {
  const waiting = (task: string): SchedulerStatus["queue"][number] => ({ project: "todo-cli", task, paused: false, problem: null });
  const status = (queue: SchedulerStatus["queue"]): SchedulerStatus => ({ running: [], queue, usage_limit_resets_at: null });

  expect([queueLabel(null), queueLabel(status([])), queueLabel(status([waiting("a-first"), waiting("b-second")]))]).toEqual([
    "Queue",
    "Queue · 0",
    "Queue · 2",
  ]);
});

it("should head a task with its title", () => {
  expect(taskHeading(task({ title: "Archive done todos", description: "Move finished todos out of the main list." }))).toEqual("Archive done todos");
});

it("should head a task with its description if it has no title", () => {
  expect(taskHeading(task({ title: null, description: "Move finished todos out of the main list." }))).toEqual("Move finished todos out of the main list.");
});

it("should head a task without trailing punctuation", () => {
  const headings = ["Add due dates,", "Add due dates:", "Add due dates; ", "Add due dates , : ;\n", "Add, due: dates; now.", "Add due dates."].map((description) =>
    taskHeading(task({ title: null, description })),
  );

  expect(headings).toEqual(["Add due dates", "Add due dates", "Add due dates", "Add due dates", "Add, due: dates; now.", "Add due dates."]);
});

it("should find the next waiting task, wrapping to the first", () => {
  const waiting = ["a", "b", "c"].map((slug) => task({ slug }));

  expect([nextWaiting(waiting, "a")?.slug, nextWaiting(waiting, "c")?.slug, nextWaiting(waiting, "elsewhere")?.slug]).toEqual(["b", "a", "a"]);
});

it("should find no next waiting task if no other task waits", () => {
  expect([nextWaiting([], "a"), nextWaiting([task({ slug: "a" })], "a")]).toEqual([undefined, undefined]);
});

it("should name the branch only if it differs from the slug", () => {
  expect([slugAndBranch("add-due-dates", "add-due-dates"), slugAndBranch("add-due-dates", "feature/due-dates"), slugAndBranch("add-due-dates", null)]).toEqual([
    "add-due-dates",
    "add-due-dates · branch feature/due-dates",
    "add-due-dates",
  ]);
});

it("should say when a task the factory is done with ended", () => {
  const at = "2026-11-28T12:00:00Z";

  expect([
    endedLabel(task({ phase: "closed", updated_at: at })),
    endedLabel(task({ phase: "cancelled", updated_at: at })),
    endedLabel(task({ phase: "published", updated_at: at })),
  ]).toEqual(["Closed 28 Nov", "Cancelled 28 Nov", undefined]);
});

it("should ask for answers if a blocked task has open questions", () => {
  const blocked = task({
    phase: "planning",
    blocked: "the planner has questions",
    open_questions: 3,
  });

  expect([
    needOf(blocked, READY),
    statusOf(blocked, READY, NOW),
    isWaitingOnYou(blocked, null, "todo-cli"),
  ]).toEqual([
    "questions",
    { text: "Waiting on you: 3 questions", tone: "human" },
    true,
  ]);
});

it("should ask for decisions if a blocked task has findings to decide", () => {
  const blocked = task({
    phase: "verification",
    blocked: "1 finding needs a decision",
    findings_awaiting_decision: 1,
  });

  expect([needOf(blocked, READY), statusOf(blocked, READY, NOW)]).toEqual([
    "findings",
    { text: "Waiting on you: 1 finding to decide", tone: "human" },
  ]);
});

it("should ask for a decision if a plan gap blocks the task", () => {
  const gap = task({ phase: "planning", blocked: "plan gap: the plan never says how dates are stored", plan_gap: { from: "building", reason: "the plan never says how dates are stored" } });
  const older = task({ phase: "planning", blocked: "plan gap: the plan never says how dates are stored" });

  expect([needOf(gap, READY), needWaitsOnYou(needOf(gap, READY)), statusOf(gap, READY, NOW), needOf(older, READY)]).toEqual([
    "plan-gap",
    true,
    { text: "Waiting on you: decide how the plan changes", tone: "human" },
    "blocked",
  ]);
});

it("should show the reason if a task is blocked on nothing it can list", () => {
  const blocked = task({
    phase: "building",
    blocked: "building failed its checks 3 times",
  });

  expect([needOf(blocked, READY), statusOf(blocked, READY, NOW)]).toEqual([
    "blocked",
    {
      text: "Waiting on you: building failed its checks 3 times",
      tone: "human",
    },
  ]);
});

it("should ask for a verdict if the plan is ready", () => {
  expect([
    needOf(task({ phase: "ready-to-build" }), READY),
    isWaitingOnYou(task({ phase: "ready-to-build" }), null, "todo-cli"),
  ]).toEqual(["plan", true]);
});

it("should keep the backlog out of what waits on the human", () => {
  expect([
    needOf(task({ phase: "backlog" }), READY),
    isWaitingOnYou(task({ phase: "backlog" }), null, "todo-cli"),
  ]).toEqual(["start", false]);
});

it("should tell a running agent from one that was never started", () => {
  const running = task({ phase: "building", agent_running: true });
  const parked = task({ phase: "building" });

  expect([
    statusOf(running, READY, NOW),
    isWaitingOnYou(running, null, "todo-cli"),
    needOf(parked, READY),
    isWaitingOnYou(parked, null, "todo-cli"),
  ]).toEqual([
    { text: "Agent is building", tone: "agent" },
    false,
    "agent-idle",
    true,
  ]);
});

it("should add the phase time to an agent's status line", () => {
  const started = task({
    phase: "building",
    agent_running: true,
    phase_clock: { seconds: 0, since: "2026-12-04T11:37:00Z" },
  });
  const unknown = task({ phase: "building", agent_running: true });

  expect([
    statusOf(started, READY, NOW).text,
    statusOf(unknown, READY, NOW).text,
  ]).toEqual(["Agent is building · 23 min", "Agent is building"]);
});

it("should leave the times out if they are not valid times", () => {
  const status: SchedulerStatus = {
    running: [{ project: "todo-cli", task: "a-task" }],
    queue: [],
    usage_limit_resets_at: null,
  };
  const garbled = task({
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
    running: [],
    queue: [
      {
        project: "todo-cli",
        task: "add-due-dates",
        paused: false,
        problem: null,
      },
      {
        project: "todo-cli",
        task: "export-json",
        paused: false,
        problem: null,
      },
      { project: "yarrtube", task: "fix-dates", paused: false, problem: null },
    ],
    usage_limit_resets_at: null,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = task({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([
    need,
    statusOf(waiting, READY, NOW, queued).text,
    needWaitsOnYou(need),
  ]).toEqual(["queued", "Waiting for an agent: 2 of 3 in the queue", false]);
});

it("should say a queued task in the neutral tone", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [
      { project: "todo-cli", task: "add-due-dates", paused: false, problem: null },
      { project: "todo-cli", task: "export-json", paused: false, problem: null },
    ],
    usage_limit_resets_at: null,
  };
  const waiting = task({ slug: "export-json", phase: "building" });

  expect(statusOf(waiting, READY, NOW, queueEntry(status, "todo-cli", "export-json"))).toEqual({
    text: "Waiting for an agent: 2 of 2 in the queue",
    tone: "neutral",
  });
});

it("should tone the side's box by whose move it is", () => {
  const needs: Need[] = ["start", "plan", "blocked", "questions", "findings", "not-ready", "agent-idle", "merge", "agent", "queued", "paused", "limited", "nothing"];

  expect(Object.fromEntries(needs.map((need) => [need, moveTone(need)]))).toEqual({
    start: "human",
    plan: "human",
    blocked: "human",
    questions: "human",
    findings: "human",
    "not-ready": "human",
    "agent-idle": "human",
    merge: "human",
    agent: "agent",
    queued: "neutral",
    paused: "neutral",
    limited: "neutral",
    nothing: "neutral",
  });
});

it("should say a paused task waits for the scheduler", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [
      { project: "todo-cli", task: "export-json", paused: true, problem: null },
    ],
    usage_limit_resets_at: null,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = task({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([
    need,
    statusOf(waiting, READY, NOW, queued).text,
    needWaitsOnYou(need),
  ]).toEqual(["paused", "Waiting: the scheduler is paused", false]);
});

it("should say a task waits for the usage limit to reset", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [{ project: "todo-cli", task: "export-json", paused: false, problem: null }],
    usage_limit_resets_at: RESETS_TODAY,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const waiting = task({ slug: "export-json", phase: "building" });
  const need = needOf(waiting, READY, queued);

  expect([need, statusOf(waiting, READY, NOW, queued), needWaitsOnYou(need), isWaitingOnYou(waiting, status, "todo-cli")]).toEqual([
    "limited",
    { text: "Waiting: the Claude usage limit resets at 19:30", tone: "neutral" },
    false,
    false,
  ]);
});

it("should say a paused task waits for the scheduler while the usage limit holds", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [{ project: "todo-cli", task: "export-json", paused: true, problem: null }],
    usage_limit_resets_at: RESETS_TODAY,
  };

  expect(needOf(task({ slug: "export-json", phase: "building" }), READY, queueEntry(status, "todo-cli", "export-json"))).toEqual("paused");
});

it("should leave a queued task with a problem idle and waiting on you", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [
      {
        project: "todo-cli",
        task: "export-json",
        paused: false,
        problem: "task 'export-json' has no worktree to work in",
      },
    ],
    usage_limit_resets_at: null,
  };
  const queued = queueEntry(status, "todo-cli", "export-json");
  const stuck = task({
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

it("should not count a queued or paused task as waiting on you, unless the scheduler is not known", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [
      {
        project: "todo-cli",
        task: "export-json",
        paused: false,
        problem: null,
      },
      {
        project: "todo-cli",
        task: "shell-completions",
        paused: true,
        problem: null,
      },
    ],
    usage_limit_resets_at: null,
  };
  const queued = task({ slug: "export-json", phase: "building" });
  const paused = task({ slug: "shell-completions", phase: "building" });

  expect([
    isWaitingOnYou(queued, status, "todo-cli"),
    isWaitingOnYou(paused, status, "todo-cli"),
    isWaitingOnYou(queued, status, "yarrtube"),
    isWaitingOnYou(queued, null, "todo-cli"),
  ]).toEqual([false, false, true, true]);
});

it("should need the project to be ready when an agent's move has no agent", () => {
  const parked = task({ phase: "planning" });

  expect([
    needOf(parked, WITHOUT_PLAYBOOKS),
    isWaitingOnYou(parked, null, "todo-cli"),
    needOf(parked, READY),
  ]).toEqual(["not-ready", true, "agent-idle"]);
});

it("should say the project is not ready in the status line", () => {
  expect(statusOf(task({ phase: "planning" }), WITHOUT_PLAYBOOKS, NOW)).toEqual(
    { text: "Waiting on you: the project is not ready", tone: "human" },
  );
});

it("should say the problem of an idle task in its status line", () => {
  const nowhere = task({
    phase: "building",
    problem: "task 'add-due-dates' has no worktree to work in",
  });

  expect(statusOf(nowhere, READY, NOW)).toEqual({
    text: "Waiting on you: task 'add-due-dates' has no worktree to work in",
    tone: "human",
  });
});

it("should ask to merge if the task is published", () => {
  expect(needOf(task({ phase: "published" }), READY)).toEqual("merge");
});

it("should need nothing if the task is closed or cancelled", () => {
  expect([
    needOf(task({ phase: "closed" }), READY),
    needOf(task({ phase: "cancelled", blocked: "old reason" }), READY),
  ]).toEqual(["nothing", "nothing"]);
});

it("should say in words everything the factory records in a task's history", () => {
  const history = [
    entry("created", "backlog", "backlog"),
    entry("started", "backlog", "planning"),
    entry("agent started", "planning", "planning"),
    entry("needs-human", "planning", "planning", "the planner has questions"),
    entry("answered", "planning", "planning", "Q1=b"),
    entry("reported done", "planning", "planning"),
    entry("gate failed", "planning", "planning", "questions answered"),
    entry(
      "agent stalled",
      "planning",
      "planning",
      "the agent reported no outcome",
    ),
    entry("done", "planning", "ready-to-build"),
    entry("feedback", "ready-to-build", "planning", "split the migration"),
    entry("approved", "ready-to-build", "building"),
    entry(
      "reported plan-gap",
      "building",
      "building",
      "no migration in the plan",
    ),
    entry("plan-gap", "building", "planning", "no migration in the plan"),
    entry("decided", "verification", "verification", "F2=fix"),
    entry("closed", "published", "closed"),
    entry("cancelled", "building", "cancelled"),
  ];

  expect(history.map(historySentence)).toEqual([
    "Task added to the backlog.",
    "You started planning.",
    "An agent started planning.",
    "Stopped for you: the planner has questions.",
    "You answered: Q1=b.",
    "The agent said it is done.",
    "Checks failed: questions answered.",
    "The agent ended with nothing to act on: the agent reported no outcome.",
    "Moved to Ready to build.",
    "You sent the plan back: split the migration.",
    "You approved the plan.",
    "The agent found a gap in the plan: no migration in the plan.",
    "Back to Planning for a gap in the plan: no migration in the plan.",
    "You decided: F2=fix.",
    "You closed the task.",
    "You cancelled the task.",
  ]);
});

it("should say how a session ended and what it reported", () => {
  const said = [
    sessionSentence(
      session({ ended: "the agent exited with status 1", seconds: 75 }),
      false,
      NOW,
    ),
    sessionSentence(
      session({
        phase: "planning",
        ended: "the agent ended",
        seconds: 600,
        outcome: "done",
      }),
      false,
      NOW,
    ),
    sessionSentence(
      session({ ended: "the agent ended", seconds: 59, outcome: "plan-gap" }),
      false,
      NOW,
    ),
    sessionSentence(
      session({
        phase: "verification",
        ended: "the agent ended",
        seconds: 61,
        outcome: "needs-human",
      }),
      false,
      NOW,
    ),
    sessionSentence(session({}), true, NOW),
    sessionSentence(session({}), false, NOW),
  ];

  expect(said).toEqual([
    "Building agent: the agent exited with status 1, 1m 15s, reported nothing",
    "Planning agent: the agent ended, 10m 0s, reported done",
    "Building agent: the agent ended, 0m 59s, reported a gap in the plan",
    "Verification agent: the agent ended, 1m 1s, stopped for you",
    "Building agent: running for 48 h 10 min",
    "Building agent: no end recorded, reported nothing",
  ]);
});

it("should say a running session is running for its elapsed time", () => {
  expect(
    sessionSentence(session({ at: "2026-12-04T11:55:00+00:00" }), true, NOW),
  ).toEqual("Building agent: running for 5 min");
});

it("should word a session that reported nothing as failed", () => {
  const rows = [
    session({ ended: "the agent exited with status 1", seconds: 75 }),
    session({ ended: "the agent was killed", seconds: 75 }),
    session({ ended: "the agent ran out of time and was stopped", seconds: 3600 }),
    session({ ended: "the agent ended", seconds: 75 }),
    session({}),
  ].map((ended) => sessionRow(ended, false, true));

  expect(rows).toEqual([
    { text: "Building · Failed: exited with status 1", failed: true },
    { text: "Building · Failed: was killed", failed: true },
    { text: "Building · Failed: ran out of time and was stopped", failed: true },
    { text: "Building · Failed: ended without reporting an outcome", failed: true },
    { text: "Building · Failed: no end recorded", failed: true },
  ]);
});

it("should word a session at the usage limit as stopped", () => {
  const rows = [
    session({ ended: "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z", seconds: 75 }),
    session({ ended: "the agent hit the Claude usage limit", seconds: 75 }),
  ].map((limited) => sessionRow(limited, false, true));

  expect(rows).toEqual([
    { text: "Building · stopped at the Claude usage limit", failed: false },
    { text: "Building · stopped at the Claude usage limit", failed: false },
  ]);
});

it("should word a session that reported or runs as before", () => {
  expect([
    sessionRow(session({ phase: "planning", ended: "the agent ended", seconds: 75, outcome: "done" }), false, true),
    sessionRow(session({ ended: "the agent ended", seconds: 75, outcome: "needs-human" }), false, true),
    sessionRow(session({}), true, true),
  ]).toEqual([
    { text: "Planning · reported done", failed: false },
    { text: "Building · stopped for you", failed: false },
    { text: "Building · running", failed: false },
  ]);
});

it("should say why no agent started from the scheduler", () => {
  const status: SchedulerStatus = {
    running: [{ project: "todo-cli", task: "add-tags" }],
    queue: [
      {
        project: "todo-cli",
        task: "add-due-dates",
        paused: false,
        problem:
          "cannot run 'add-due-dates': no playbook declared for planning",
      },
      {
        project: "todo-cli",
        task: "export-json",
        paused: false,
        problem: null,
      },
      {
        project: "todo-cli",
        task: "shell-completions",
        paused: true,
        problem: null,
      },
    ],
    usage_limit_resets_at: null,
  };

  const lines = [
    "add-due-dates",
    "export-json",
    "shell-completions",
    "add-tags",
    "archive-done",
  ].map((slug) => schedulerLine(status, "todo-cli", slug, task({ slug }), NOW));

  expect(lines).toEqual([
    {
      text: "No agent started: cannot run 'add-due-dates': no playbook declared for planning",
      danger: true,
    },
    { text: "Waiting for an agent: 2 of 3 in the queue.", danger: false },
    { text: "Waiting: the scheduler is paused.", danger: false },
    { text: "An agent is at work.", danger: false },
    null,
  ]);
});

it("should say in the scheduler line that the task waits for the usage limit", () => {
  const status: SchedulerStatus = {
    running: [],
    queue: [{ project: "todo-cli", task: "export-json", paused: false, problem: null }],
    usage_limit_resets_at: RESETS_TODAY,
  };

  expect(schedulerLine(status, "todo-cli", "export-json", task({ slug: "export-json" }), NOW)).toEqual({
    text: "Waiting: the Claude usage limit resets at 19:30.",
    danger: false,
  });
});

it("should find when the task entered its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at("2026-12-01T10:00:00Z", entry("started", "backlog", "planning")),
    at(
      "2026-12-01T10:20:00Z",
      entry("needs-human", "planning", "planning", "the planner has questions"),
    ),
    at("2026-12-01T10:30:00Z", entry("answered", "planning", "planning", "Q1")),
  ];

  expect(phaseEnteredAt(history, "planning")).toEqual("2026-12-01T10:00:00Z");
});

it("should find the latest entry if the task came back to its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at("2026-12-01T10:00:00Z", entry("started", "backlog", "planning")),
    at(
      "2026-12-01T10:40:00Z",
      entry("done", "planning", "ready-to-build", "checks passed"),
    ),
    at(
      "2026-12-01T11:20:00Z",
      entry(
        "feedback",
        "ready-to-build",
        "planning",
        "Accept words like tomorrow",
      ),
    ),
  ];

  expect(phaseEnteredAt(history, "planning")).toEqual("2026-12-01T11:20:00Z");
});

it("should take the creation for a task in the backlog", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
  ];

  expect(phaseEnteredAt(history, "backlog")).toEqual("2026-12-01T09:00:00Z");
});

it("should find nothing if no entry moved the task into its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at(
      "2026-12-01T10:00:00Z",
      entry("agent started", "publishing", "publishing"),
    ),
  ];

  expect(phaseEnteredAt(history, "publishing")).toEqual(undefined);
});

it("should say the description was edited", () => {
  expect(historySentence(entry("edited", "backlog", "backlog"))).toEqual("You edited the description.");
});

it("should split the log out of a history entry", () => {
  const stalled = entry(
    "agent stalled",
    "building",
    "building",
    "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/add-due-dates/logs/agents/20261204T145054Z-building.jsonl",
  );

  expect(historyLine(stalled)).toEqual({
    text: "The agent ended with nothing to act on: the agent exited with status 1 without reporting an outcome.",
    log: "20261204T145054Z-building.jsonl",
  });
});

it("should leave a history entry without a log whole", () => {
  const noted = entry("gate failed", "building", "building", "lint failed");

  expect([historyLine(noted), historyLine(entry("created", "backlog", "backlog"))]).toEqual([
    { text: historySentence(noted), log: undefined },
    { text: "Task added to the backlog.", log: undefined },
  ]);
});

it("should show as it is a history event it does not know", () => {
  expect(
    historySentence(entry("reopened", "closed", "backlog", "by hand")),
  ).toEqual("reopened: by hand.");
});

it("should say how many tasks are in progress in each phase", () => {
  const phases: Phase[] = [
    "backlog",
    "planning",
    "ready-to-build",
    "verification",
    "publishing",
    "publishing",
    "published",
    "closed",
    "cancelled",
  ];

  expect(inProgressSummary(phases.map((phase) => task({ phase })))).toEqual(
    "5 tasks in progress (1 planning, 1 ready to build, 1 verifying, 2 publishing)",
  );
});

it("should say no task is in progress without a breakdown", () => {
  expect(
    inProgressSummary([task({ phase: "backlog" }), task({ phase: "closed" })]),
  ).toEqual("0 tasks in progress");
});

it("should say a single task in progress in the singular", () => {
  expect(inProgressSummary([task({ phase: "building" })])).toEqual(
    "1 task in progress (1 building)",
  );
});

function task(overrides: Partial<Task>): Task {
  return {
    slug: "a-task",
    title: null,
    description: "A task.",
    phase: "backlog",
    blocked: null,
    failed_gates: 0,
    failed_checks: null,
    problem: null,
    pull_request_url: null,
    worktree: null,
    branch: null,
    plan: null,
    waits_on: "human",
    agent_running: false,
    agent_started_at: null,
    phase_clock: null,
    round_cap: null,
    open_questions: 0,
    findings_awaiting_decision: 0,
    plan_progress: null,
    updated_at: "2026-12-01T12:00:00.000Z",
    ...overrides,
  };
}

function entry(
  event: string,
  from: Phase,
  to: Phase,
  note: string | null = null,
): HistoryEntry {
  return { at: "2026-12-01T10:00:00+00:00", event, from, to, note };
}

function at(when: string, history: HistoryEntry): HistoryEntry {
  return { ...history, at: when };
}

function session(overrides: Partial<AgentSession>): AgentSession {
  return {
    at: "2026-12-02T11:50:00+00:00",
    phase: "building",
    log: "20261202T115000Z-building.jsonl",
    ended: null,
    seconds: null,
    outcome: null,
    usage: null,
    ...overrides,
  };
}
