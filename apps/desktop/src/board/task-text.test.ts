import { expect, it } from "vitest";
import type {
  AgentSession,
  HistoryEntry,
  Phase,
  ProjectBoard,
  Question,
  SchedulerStatus,
  Task,
} from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS } from "../test-support/fake-board";
import {
  agentsAtWork,
  answerText,
  claudeUsageText,
  endedLabel,
  historySentence,
  isWaitingOnYou,
  moveTone,
  needOf,
  needWaitsOnYou,
  nextWaiting,
  phaseEnteredAt,
  queueEntry,
  queueLabel,
  schedulerLine,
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
  const waiting = (task: string): SchedulerStatus["queue"][number] => ({ project: "todo-cli", task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null });
  const status = (queue: SchedulerStatus["queue"]): SchedulerStatus => ({ max_agents: 2, running: [], queue, usage_limit_resets_at: null });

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
    endedLabel(task({ phase: "review", updated_at: at })),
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
    max_agents: 2, running: [{ project: "todo-cli", task: "a-task", log: null }],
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
    max_agents: 2, running: [],
    queue: [
      {
        project: "todo-cli",
        task: "add-due-dates",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: null,
      },
      {
        project: "todo-cli",
        task: "export-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: null,
      },
      { project: "yarrtube", task: "fix-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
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
    max_agents: 2, running: [],
    queue: [
      { project: "todo-cli", task: "add-due-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
      { project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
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
  const needs: Need[] = ["start", "plan", "blocked", "questions", "findings", "not-ready", "agent-idle", "review", "agent", "queued", "paused", "limited", "nothing"];

  expect(Object.fromEntries(needs.map((need) => [need, moveTone(need)]))).toEqual({
    start: "human",
    plan: "human",
    blocked: "human",
    questions: "human",
    findings: "human",
    "not-ready": "human",
    "agent-idle": "human",
    review: "neutral",
    agent: "agent",
    queued: "neutral",
    paused: "neutral",
    limited: "neutral",
    nothing: "neutral",
  });
});

it("should say a paused task waits for the scheduler", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [],
    queue: [
      { project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: true, problem: null },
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
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null }],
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
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: true, problem: null }],
    usage_limit_resets_at: RESETS_TODAY,
  };

  expect(needOf(task({ slug: "export-json", phase: "building" }), READY, queueEntry(status, "todo-cli", "export-json"))).toEqual("paused");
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
    max_agents: 2, running: [],
    queue: [
      {
        project: "todo-cli",
        task: "export-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: null,
      },
      {
        project: "todo-cli",
        task: "shell-completions",
        waiting_since: "2026-12-04T10:00:00Z",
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

it("should derive the needs of review, revise and merging tasks", () => {
  const tasks = [
    task({ phase: "review", waits_on: "pull-request", waiting_for: "checks" }),
    task({ phase: "review", waits_on: "human", waiting_for: "approval" }),
    task({ phase: "review", waits_on: "pull-request" }),
    task({ phase: "revise", waits_on: "agent", agent_running: true }),
    task({ phase: "merging", waits_on: "pull-request" }),
    task({ phase: "merging", waits_on: "human", blocked: "merge failed: Head branch was modified" }),
  ];

  expect(tasks.map((each) => [needOf(each, READY), needWaitsOnYou(needOf(each, READY))])).toEqual([
    ["review", false],
    ["approve", true],
    ["review", false],
    ["agent", false],
    ["merging", false],
    ["blocked", true],
  ]);
});

it("should say the status of review needs", () => {
  const tasks = [
    task({ phase: "review", waiting_for: "checks" }),
    task({ phase: "review", waiting_for: "mergeability" }),
    task({ phase: "review" }),
    task({ phase: "review", waiting_for: "approval" }),
    task({ phase: "merging" }),
    task({ phase: "revise", agent_running: true }),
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

it("should say the review history events", () => {
  const history = [
    entry("revise", "review", "revise", "comments"),
    entry("rebased", "review", "review"),
    entry("round cap reached", "review", "review", "comments"),
    entry("route auto", "review", "review", "low"),
    entry("route human", "review", "review", "touches billing"),
    entry("comment r12 done", "revise", "revise", "renamed"),
    entry("ready to merge", "review", "merging", "route auto"),
    entry("merge postponed", "merging", "review", "comments"),
    entry("merge failed", "merging", "merging", "Head branch was modified"),
    entry("merged", "merging", "closed", "squash"),
    entry("merged outside", "review", "closed"),
    entry("pull request closed", "review", "review"),
  ];

  expect(history.map(historySentence)).toEqual([
    "Sent to revise: comments.",
    "The factory rebased the branch.",
    "Too many revise rounds: stopped for you: comments.",
    "Route: merges alone: low.",
    "Route: needs a person: touches billing.",
    "Comment r12: done: renamed.",
    "Ready to merge: route auto.",
    "Merge put off: comments.",
    "The merge failed: Head branch was modified.",
    "Merged: squash.",
    "Merged outside the factory.",
    "The pull request was closed.",
  ]);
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
    entry("closed", "review", "closed"),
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

it("should say why no agent started from the scheduler", () => {
  const status: SchedulerStatus = {
    max_agents: 2, running: [{ project: "todo-cli", task: "add-tags", log: null }],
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
        problem: null,
      },
      {
        project: "todo-cli",
        task: "shell-completions",
        waiting_since: "2026-12-04T10:00:00Z",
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
    max_agents: 2, running: [],
    queue: [{ project: "todo-cli", task: "export-json", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null }],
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

it("should show as it is a history event it does not know", () => {
  expect(
    historySentence(entry("reopened", "closed", "backlog", "by hand")),
  ).toEqual("reopened: by hand.");
});

it("should say the answer of a question as its option's text or as written", () => {
  const options = [
    { key: "a", text: "In a table of their own" },
    { key: "b", text: "On the task row" },
  ];

  expect([
    answerText(question({ options, answer: "b" })),
    answerText(question({ options, answer: "Somewhere else" })),
    answerText(question({ options: [], answer: "In ~/.config/todo/" })),
  ]).toEqual(["On the task row", "Somewhere else", "In ~/.config/todo/"]);
});

it("should say no answer while a question is open or has none", () => {
  expect([
    answerText(question({ status: "open", answer: null })),
    answerText(question({ status: "open", answer: "a" })),
    answerText(question({ answer: null })),
  ]).toEqual([undefined, undefined, undefined]);
});

it("should list the agents at work oldest first, naming other projects", () => {
  const working = (slug: string, title: string, phase: Phase, started: string) =>
    task({ slug, title, phase, waits_on: "agent", agent_running: true, agent_started_at: started });
  const projects = [
    project("todo-cli", [
      working("queue-fix", "Queue fix", "building", "2026-12-04T11:48:00Z"),
      task({ slug: "idle", title: "Idle", phase: "planning", waits_on: "agent" }),
      working("json-output", "JSON output", "verification", "2026-12-04T11:30:00Z"),
    ]),
    project("yarrtube", [working("fix-dates", "Fix dates", "publishing", "2026-12-04T11:57:00Z")]),
    project("api", [working("login", "Login", "planning", "2026-12-04T11:00:00Z")]),
  ];

  expect(agentsAtWork(projects, "todo-cli", NOW)).toEqual([
    "api: Login · planning · 1 h 00 min",
    "JSON output · verifying · 30 min",
    "Queue fix · building · 12 min",
    "yarrtube: Fix dates · publishing · 3 min",
  ]);
});

it("should leave out the elapsed time of an agent whose start is not known", () => {
  const verifying = task({ title: "Queue fix", phase: "verification", waits_on: "agent", agent_running: true, agent_started_at: null });

  expect(agentsAtWork([project("todo-cli", [verifying])], "todo-cli", NOW)).toEqual(["Queue fix · verifying"]);
});

it("should say the Claude usage and when it resets", () => {
  const now = new Date(2026, 11, 5, 15, 20);
  const usage = (resets: Date) => ({ percent: 64, resets_at: resets.toISOString() });

  expect([
    claudeUsageText(usage(new Date(2026, 11, 5, 18, 0)), now),
    claudeUsageText(usage(new Date(2026, 11, 6, 2, 0)), now),
  ]).toEqual(["Claude usage: 64% · resets 18:00", "Claude usage: 64% · resets 6 Dec 02:00"]);
});

it("should say nothing of the Claude usage when unknown or reset", () => {
  const reset = { percent: 64, resets_at: "2026-12-04T11:59:00Z" };

  expect([claudeUsageText(null, NOW), claudeUsageText(undefined, NOW), claudeUsageText(reset, NOW)]).toEqual([
    undefined,
    undefined,
    undefined,
  ]);
});

function project(name: string, tasks: Task[]): ProjectBoard {
  return { name, repository: `~/code/${name}`, readiness: READY, tasks, error: null };
}

function task(overrides: Partial<Task>): Task {
  return {
    slug: "a-task",
    title: null,
    title_pending: false,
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

function question(overrides: Partial<Question>): Question {
  return {
    id: "Q1",
    phase: "planning",
    question: "Where should due dates be stored?",
    context: null,
    options: [{ key: "a", text: "In a table of their own" }],
    recommendation: "a",
    status: "answered",
    answer: "a",
    ...overrides,
  };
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
