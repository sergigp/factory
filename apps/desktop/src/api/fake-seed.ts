import type { Comment, Finding, HistoryEntry, Phase, PlanFile, Question, Task } from "./factory";
import type { FakeProject } from "./fake-project";
import { settle, type FakeTask } from "./fake-task";

/** The sample factory the app shows until it talks to the real one, as it
 * stands at `now`: demo mode runs on it, and tests that want a full board. */
export function seedProjects(now: Date): FakeProject[] {
  const ago = (minutes: number) => new Date(now.getTime() - minutes * 60_000).toISOString();
  const days = (count: number) => ago(count * 24 * 60);
  /** `minutes` ago, but never before today began, so what closed "today" does, whatever the hour. */
  const today = (minutes: number) => {
    const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    return new Date(Math.max(now.getTime() - minutes * 60_000, midnight + 60_000)).toISOString();
  };
  const later = (at: string, seconds: number) => new Date(Date.parse(at) + seconds * 1000).toISOString();
  /** The name the factory gives the log of a building session started at `at`. */
  const logOf = (at: string) => `${at.replace(/[-:]/g, "").slice(0, 15)}Z-building.jsonl`;
  const logPath = (at: string) => `/home/me/.factory/factory/tasks/import-from-csv/logs/agents/${logOf(at)}`;
  /** When the three building runs of `import-from-csv` started, each failing after a minute. */
  const failedRuns = [ago(29), ago(20), ago(11)];

  const todoCli: FakeTask[] = [
    seeded({ slug: "archive-done-todos", description: "Move finished todos out of the main list into an archive file.", phase: "backlog", updated_at: days(1) }),
    seeded({ slug: "colour-output-by-priority", description: "Colour output by priority: high in red, low in grey, when the terminal supports it.", phase: "backlog", updated_at: days(2) }),
    seeded(
      { slug: "config-file-support", description: "Read defaults from a config file in the home directory.", phase: "planning", blocked: "the planner has questions", plan: "openspec/changes/config-file-support", updated_at: ago(12) },
      {
        asked: true,
        questions: configQuestions,
        plan_files: planOf("config-file-support", "Defaults come from a config file.", [
          ["Config value objects", false],
          ["Read the file", false],
        ]),
        history: [
          entry(days(1), "created", "backlog", "backlog"),
          entry(ago(40), "started", "backlog", "planning"),
          entry(ago(30), "needs-human", "planning", "planning", "the planner has questions"),
          entry(ago(18), "answered", "planning", "planning", "Q1"),
          entry(ago(12), "needs-human", "planning", "planning", "the planner has questions"),
        ],
      },
    ),
    seeded(
      { slug: "add-due-dates", description: "Set a due date on a todo and see what is overdue.", phase: "ready-to-build", plan: "openspec/changes/add-due-dates", updated_at: ago(25) },
      {
        asked: true,
        plan_files: dueDatesPlan,
        history: [
          entry(days(2), "created", "backlog", "backlog"),
          entry(ago(60), "started", "backlog", "planning"),
          entry(ago(52), "needs-human", "planning", "planning", "the planner has questions"),
          entry(ago(49), "answered", "planning", "planning", "Q1"),
          entry(ago(25), "done", "planning", "ready-to-build", "checks passed"),
        ],
        questions: [
          {
            id: "Q1",
            phase: "planning",
            question: "Which date formats should --due accept?",
            context: undefined,
            options: [
              { key: "a", text: "ISO dates only (2026-12-24)." },
              { key: "b", text: "ISO dates and words like tomorrow." },
            ],
            recommendation: "a",
            status: "answered",
            answer: "a",
          },
        ],
      },
    ),
    seeded(
      { slug: "export-list-as-json", description: "A --json flag on the list command, for scripts.", phase: "building", agent_running: true, plan: "openspec/changes/export-list-as-json", updated_at: ago(14) },
      {
        asked: true,
        plan_files: planOf("export-list-as-json", "Scripts need the list as JSON.", [
          ["JSON view of a todo", true],
          ["--json on the list command", true],
          ["An empty list is []", false],
          ["Errors as JSON", false],
          ["Help text", false],
        ]),
        history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(90), "started", "backlog", "planning"), entry(ago(15), "approved", "ready-to-build", "building")],
        sessions: [
          { at: ago(88), phase: "planning", log: "logs/20261201T103200-planning.jsonl", ended: undefined, seconds: undefined, outcome: undefined, usage: undefined },
          { at: ago(14), phase: "building", log: "logs/20261201T114600-building.jsonl", ended: undefined, seconds: undefined, outcome: undefined, usage: undefined },
        ],
      },
    ),
    seeded(
      { slug: "undo-last-command", description: "Undo the last command, as long as nothing else changed the todo file since,", phase: "building", plan: "openspec/changes/undo-last-command", updated_at: ago(6) },
      { asked: true, history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(70), "started", "backlog", "planning"), entry(ago(6), "approved", "ready-to-build", "building")] },
    ),
    seeded(
      { slug: "todo-notes", description: "Keep a note on a todo.", phase: "planning", plan: "openspec/changes/todo-notes", updated_at: ago(8) },
      { history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(8), "started", "backlog", "planning")] },
    ),
    seeded(
      { slug: "shell-completions", description: "Generate shell completions for bash, zsh and fish.", phase: "building", blocked: "round cap reached in building; gate failed: lint", failed_gates: 3, failed_checks: "lint", plan: "openspec/changes/shell-completions", updated_at: ago(4) },
      {
        asked: true,
        uncommitted_files: 2,
        plan_files: planOf("shell-completions", "Shells should complete the commands.", [
          ["A completions command", true],
          ["bash, zsh and fish", true],
          ["Install notes", false],
        ]),
        sessions: [
          { at: ago(44), phase: "building", log: "logs/20261201T112100-building.jsonl", ended: "the agent ended", seconds: 1680, outcome: "done", usage: undefined },
          { at: ago(16), phase: "building", log: "logs/20261201T114900-building.jsonl", ended: "the agent ended", seconds: 540, outcome: "done", usage: undefined },
          { at: ago(4), phase: "building", log: "20261201T115800Z-building.jsonl", ended: "the agent exited with status 1", seconds: 75, outcome: undefined, usage: undefined },
        ],
        history: [
          entry(days(2), "created", "backlog", "backlog"),
          entry(ago(26 * 60), "approved", "ready-to-build", "building"),
          entry(
            ago(25 * 60),
            "agent stalled",
            "building",
            "building",
            "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/shell-completions/logs/agents/20261201T115800Z-building.jsonl",
          ),
          entry(ago(16), "gate failed", "building", "building", "test, lint"),
          entry(ago(7), "gate failed", "building", "building", "lint"),
          entry(ago(4), "gate failed", "building", "building", "lint"),
          entry(ago(4), "needs-human", "building", "building", "round cap reached in building; gate failed: lint"),
        ],
      },
    ),
    seeded(
      { slug: "import-from-csv", description: "Import todos from a CSV file.", phase: "building", blocked: "building stopped after 3 failed runs", plan: "openspec/changes/import-from-csv", updated_at: ago(10) },
      {
        asked: true,
        plan_files: planOf("import-from-csv", "Todos kept elsewhere should come in at once.", [
          ["CSV row to todo", false],
          ["import command", false],
        ]),
        sessions: failedRuns.map((at) => ({ at, phase: "building" as const, log: logOf(at), ended: "the agent exited with status 1", seconds: 60, outcome: undefined, usage: undefined })),
        history: [
          entry(days(1), "created", "backlog", "backlog"),
          entry(ago(120), "started", "backlog", "planning"),
          entry(ago(90), "done", "planning", "ready-to-build", "checks passed"),
          entry(ago(40), "approved", "ready-to-build", "building"),
          ...failedRuns.flatMap((at) => [
            entry(at, "agent started", "building", "building"),
            entry(later(at, 60), "agent stalled", "building", "building", `the agent exited with status 1 without reporting an outcome; its log is ${logPath(at)}`),
          ]),
          entry(ago(10), "needs-human", "building", "building", `the agent exited with status 1 without reporting an outcome; its log is ${logPath(failedRuns[2] ?? "")}`),
        ],
      },
    ),
    seeded(
      { slug: "priority-levels", description: "Give each todo a priority and sort by it.", phase: "verification", blocked: "2 findings need a decision", plan: "openspec/changes/priority-levels", updated_at: ago(9) },
      {
        asked: true,
        audited: true,
        findings: priorityFindings,
        plan_files: planOf("priority-levels", "Some todos matter more than others.", [
          ["Priority value object", true],
          ["--priority on todo add", true],
          ["Sort the list by priority", true],
          ["Document the levels", false],
        ]),
        history: [
          entry(days(1), "created", "backlog", "backlog"),
          entry(ago(80), "started", "backlog", "planning"),
          entry(ago(65), "done", "planning", "ready-to-build", "checks passed"),
          entry(ago(55), "approved", "ready-to-build", "building"),
          entry(ago(27), "done", "building", "verification", "checks passed"),
          entry(ago(9), "needs-human", "verification", "verification", "2 findings need a decision"),
        ],
      },
    ),
    seeded(
      {
        slug: "sort-by-created-date",
        description: "A --sort created option on the list command.",
        phase: "review",
        pull_request_url: "https://github.com/sample/todo-cli/pull/14",
        waiting_for: "checks",
        pull_request_status: {
          state: "open",
          review: "none",
          up_to_date: true,
          checks: [
            { name: "build", result: "passed" },
            { name: "lint", result: "passed" },
            { name: "test", result: "pending" },
          ],
        },
        updated_at: ago(60),
      },
      { asked: true, audited: true, history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(60), "done", "publishing", "review", "pull request open")] },
    ),
    seeded(
      {
        slug: "search-todos",
        description: "Search the todos by text.",
        phase: "planning",
        agent_running: true,
        agent_started_at: ago(5),
        plan: "openspec/changes/search-todos",
        updated_at: ago(5),
      },
      {
        history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(5), "started", "backlog", "planning")],
        sessions: [{ at: ago(5), phase: "planning", log: logOf(ago(5)).replace("building", "planning"), ended: undefined, seconds: undefined, outcome: undefined, usage: undefined }],
      },
    ),
    seeded(
      {
        slug: "todo-templates",
        description: "Start a todo from a saved template.",
        phase: "review",
        pull_request_url: "https://github.com/sample/todo-cli/pull/42",
        waiting_for: "approval",
        route: { kind: "human", reasons: ["above your auto-merge level"], set_by_person: false },
        pull_request_status: {
          state: "open",
          review: "none",
          up_to_date: true,
          checks: [
            { name: "build", result: "passed" },
            { name: "lint", result: "passed" },
            { name: "test", result: "passed" },
          ],
        },
        updated_at: ago(75),
      },
      { asked: true, audited: true, history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(75), "done", "publishing", "review", "pull request open")] },
    ),
    seeded(
      {
        slug: "todo-stats",
        description: "Show statistics about the todos.",
        phase: "merging",
        pull_request_url: "https://github.com/sample/todo-cli/pull/43",
        pull_request_status: {
          state: "open",
          review: "approved",
          up_to_date: true,
          checks: [
            { name: "build", result: "passed" },
            { name: "lint", result: "passed" },
            { name: "test", result: "passed" },
          ],
        },
        updated_at: ago(30),
      },
      { asked: true, audited: true, history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(30), "ready to merge", "review", "merging")] },
    ),
    worked(seeded(
      { slug: "pin-todos", description: "Pin a todo to the top of the list.", phase: "closed", pull_request_url: "https://github.com/sample/todo-cli/pull/41", pull_request_status: { state: "merged", review: "approved", up_to_date: true, checks: [] }, plan: "openspec/changes/pin-todos", updated_at: today(20) },
      {
        history: [
          entry(days(1), "created", "backlog", "backlog"),
          entry(today(300), "started", "backlog", "planning"),
          entry(today(280), "done", "planning", "ready-to-build"),
          entry(today(275), "approved", "ready-to-build", "building"),
          entry(today(60), "done", "publishing", "review"),
          entry(today(20), "merged", "merging", "closed", "squash"),
        ],
        plan_files: planOf("pin-todos", "Some todos stay on top.", [["Pin flag", true], ["list order", true]]).map((file) => ({ ...file, path: file.path.replace("openspec/changes/pin-todos/", "") })),
        plan_source: { folder: "openspec/changes/archive/2026-12-07-pin-todos", branch: "main" },
      },
    ), ["planning", 360, 1.4], ["building", 1140, 6.2], ["verification", 1800, 3.1], ["publishing", 480, 0.75]),
    worked(seeded(
      { slug: "todo-reminders", description: "Remind me of what is due.", phase: "cancelled", kept_branch: "todo-reminders", updated_at: today(40) },
      { history: [entry(days(1), "created", "backlog", "backlog"), entry(today(40), "cancelled", "planning", "cancelled")] },
    ), ["planning", 100, 0.5]),
    worked(closed("add-done-command", "Add a done command.", days(3)), ["planning", 420, 2], ["building", 1900, 7.5], ["verification", 600, 2.2], ["publishing", 180, 0.8]),
    worked(closed("show-count-in-prompt", "Show a count of open todos for the shell prompt.", days(5)), ["planning", 300, 1.4], ["building", 1100, 4.2]),
    worked(closed("fix-typo-help-text", "Fix a typo in the help text.", days(6)), ["building", 120, 1.1], ["publishing", 60, 0.5]),
    worked(seeded({ slug: "remote-sync", description: "Sync todos with a remote server.", phase: "cancelled", kept_branch: "remote-sync", updated_at: days(4) }, { history: [entry(days(6), "created", "backlog", "backlog"), entry(days(4), "cancelled", "planning", "cancelled")] }), ["planning", 720, 1.1]),
    worked(seeded({ slug: "interactive-mode", description: "An interactive mode with arrow keys.", phase: "cancelled", kept_branch: "interactive-mode", updated_at: days(7) }, { history: [entry(days(9), "created", "backlog", "backlog"), entry(days(7), "cancelled", "building", "cancelled")] }), ["planning", 700, 3], ["building", 2100, 9]),
    // Older tasks, which only the Archive lists: last week, the week before and earlier months.
    worked(merged("export-to-markdown", "Export the todos as a markdown checklist.", "https://github.com/sample/todo-cli/pull/38", days(8)), ["planning", 600, 2.4], ["building", 3000, 12.6], ["verification", 900, 3.1], ["publishing", 240, 1.2], ["revise", 180, 0.9]),
    worked(cancelledAt("sync-with-calendar", "Show due todos in the system calendar.", days(10)), ["planning", 2400, 6.3]),
    worked(merged("sort-by-priority", "Sort the list by priority.", "https://github.com/sample/todo-cli/pull/35", days(9)), ["planning", 1500, 5], ["building", 9600, 31], ["verification", 2400, 8], ["publishing", 600, 2]),
    cancelledAt("web-dashboard", "A web dashboard for the todos.", days(11)),
    worked(merged("shell-completions", "Complete commands and todo names in the shell.", "https://github.com/sample/todo-cli/pull/30", days(40)), ["planning", 900, 4], ["building", 6720, 18.75]),
    worked(pullRequestClosed("rewrite-in-go", "Rewrite the tool in Go.", "https://github.com/sample/todo-cli/pull/27", days(45)), ["planning", 1200, 8], ["building", 9000, 40]),
    cancelledAt("encrypted-storage", "Keep the todo file encrypted.", days(75)),
    worked(merged("first-release", "Prepare the first release.", "https://github.com/sample/todo-cli/pull/12", days(400)), ["building", 19800, 58]),
    // One task for each state of the task screen the ones above do not show.
    seeded(
      { slug: "share-a-list", title: "Share a list", description: "## Why\n\nA list should be shareable with someone else.\n\n- A `share` command\n- A read-only copy", phase: "backlog", updated_at: days(1) },
      { attachments: ["01-sketch.png", "02-flow.png"].map((name) => ({ name, media_type: "image/png", bytes: PIXEL.length, path: `~/.factory/tasks/share-a-list/attachments/${name}` })), images: { "01-sketch.png": pixel(), "02-flow.png": pixel() } },
    ),
    seeded(
      {
        slug: "recurring-todos",
        description: "Repeat a todo every day, week or month.",
        phase: "planning",
        blocked: "plan gap: the plan does not say what happens to a missed repeat",
        plan_gap: { from: "building", reason: "The plan does not say what happens to a missed repeat." },
        plan: "openspec/changes/recurring-todos",
        updated_at: ago(22),
      },
      {
        asked: true,
        plan_files: planOf("recurring-todos", "Some todos come back.", [["Repeat value object", true], ["Next occurrence", false]]),
        history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(50), "approved", "ready-to-build", "building"), entry(ago(22), "plan-gap", "building", "planning", "the plan does not say what happens to a missed repeat")],
      },
    ),
    {
      ...worked(
        seeded(
          {
            slug: "tag-todos",
            description: "Tag a todo and list by tag.",
            phase: "review",
            plan: "openspec/changes/tag-todos",
            pull_request_url: "https://github.com/sample/todo-cli/pull/48",
            waiting_for: "checks",
            pull_request_status: { state: "open", review: "none", up_to_date: true, checks: [{ name: "tests", result: "passed" }, { name: "ci green", result: "failed" }] },
            changes: { files: 14, insertions: 220, deletions: 31 },
            updated_at: ago(35),
          },
          {
            asked: true,
            audited: true,
            plan_files: planOf("tag-todos", "Todos group by topic.", [["Tag value object", true], ["list --tag", true]]),
            history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(300), "started", "backlog", "planning"), entry(ago(240), "approved", "ready-to-build", "building"), entry(ago(120), "done", "building", "verification"), entry(ago(60), "done", "verification", "publishing"), entry(ago(35), "done", "publishing", "review", "pull request open")],
          },
        ),
        ["planning", 900, 3.2],
        ["building", 5400, 22.4],
        ["verification", 1500, 6.1],
        ["publishing", 480, 1.9],
      ),
    },
    worked(
      seeded(
        {
          slug: "archive-by-month",
          description: "Group the archived todos by month.",
          phase: "publishing",
          blocked: "publishing has a question",
          plan: "openspec/changes/archive-by-month",
          changes: { files: 3, insertions: 48, deletions: 5 },
          updated_at: ago(18),
        },
        {
          asked: true,
          audited: true,
          plan_files: planOf("archive-by-month", "Old todos are found by when they were done.", [["Month heading", true]]),
          history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(60), "done", "verification", "publishing"), entry(ago(18), "needs-human", "publishing", "publishing", "publishing has a question")],
          questions: [
            { id: "Q1", phase: "planning", question: "Which date groups a todo?", context: undefined, options: [{ key: "a", text: "The day it was done." }], recommendation: "a", status: "answered", answer: "a" },
            {
              id: "Q2",
              phase: "publishing",
              question: "CI fails because the change is not archived. How do we finish?",
              context: "Publishing may not archive the change itself.",
              options: [
                { key: "a", text: "You archive it by hand." },
                { key: "b", text: "Publishing runs again." },
              ],
              recommendation: "a",
              status: "open",
              answer: undefined,
            },
          ],
        },
      ),
      ["planning", 600, 2.1],
      ["building", 1800, 7.4],
    ),
  ];

  const yarrtube: FakeTask[] = [
    seeded(
      { slug: "retry-failed-downloads", description: "Retry a failed download three times before giving up.", phase: "planning", updated_at: ago(3) },
      {
        history: [entry(ago(5), "created", "backlog", "backlog"), entry(ago(3), "started", "backlog", "planning")],
        run_failures: [
          {
            at: ago(2),
            phase: "planning",
            message: "cannot run 'retry-failed-downloads': no playbook declared for planning; set `playbook` under [planning] in the config",
          },
        ],
      },
    ),
    seeded({ slug: "subtitle-language-picker", description: "Let the viewer pick the subtitle language.", phase: "publishing", agent_running: true, updated_at: ago(2) }, { asked: true, audited: true }),
    seeded({ slug: "cache-channel-thumbnails", description: "Cache channel thumbnails on disk.", phase: "review", pull_request_url: "https://github.com/sample/yarrtube/pull/31", updated_at: ago(120) }, { asked: true, audited: true, pull_request_merged: true }),
    worked(closed("log-rotation", "Rotate the server logs daily.", days(4)), ["building", 300, 2]),
  ];

  /** The tasks numbered 1, 2, 3… in the order given, as a project's server numbers them. */
  const numbered = (tasks: FakeTask[]): FakeTask[] => tasks.map((fake, index) => ({ ...fake, task: { ...fake.task, number: index + 1 } }));
  return [
    { name: "todo-cli", repository: "~/dev/personal/todo-cli", tasks: numbered(todoCli), comments: sampleComments() },
    { name: "yarrtube", repository: "~/dev/personal/yarrtube", tasks: numbered(yarrtube) },
    { name: "dotfiles", repository: "~/dotfiles", tasks: [] },
  ];
}

/** The review comments of the sample's pull requests, by task slug. */
function sampleComments(): Record<string, readonly Comment[]> {
  const at = new Date(0).toISOString();
  return {
    "tag-todos": [
      { id: "C1", kind: "inline", author: "alex", bot: false, path: "src/cli/list.rs", line: 12, body: "Should the tag filter ignore case?", created_at: at },
      { id: "C2", kind: "conversation", author: "ci-bot", bot: true, body: "The job `ci green` failed.", created_at: at },
    ],
  };
}

/** A one-pixel PNG, the bytes of the sample's images. */
const PIXEL = Uint8Array.from(atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="), (char) => char.charCodeAt(0));
const pixel = () => new Blob([PIXEL], { type: "image/png" });

const configQuestions: Question[] = [
  {
    id: "Q1",
    phase: "planning",
    question: "Where should the file live?",
    context: undefined,
    options: [
      { key: "a", text: "In ~/.config/todo/, following XDG." },
      { key: "b", text: "In ~/.todorc." },
    ],
    recommendation: "a",
    status: "answered",
    answer: "a",
  },
  {
    id: "Q2",
    phase: "planning",
    question: "Which format should the config file use?",
    context: "The repo already depends on a TOML parser for its storage file.",
    options: [
      { key: "a", text: "TOML. No new dependency." },
      { key: "b", text: "YAML. Adds one dependency." },
      { key: "c", text: "JSON. No comments in the file." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q3",
    phase: "planning",
    question: "What wins when a flag and the config file disagree?",
    context: "Decides whether the config holds defaults or hard settings.",
    options: [
      { key: "a", text: "The flag. The config only sets defaults." },
      { key: "b", text: "The config file." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q4",
    phase: "planning",
    question: "Which settings should the first version support?",
    context: "Open question. Sets the size of the first version.",
    options: [],
    recommendation: "Only the default sort order and the storage path.",
    status: "open",
    answer: undefined,
  },
];

const priorityFindings: Finding[] = [
  { id: "F1", severity: "medium", category: "tests", location: "tests/sort.rs:8", summary: "No test for an empty list", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F2",
    severity: "high",
    category: "correctness",
    location: "src/todo.rs:42",
    summary: "Two todos with the same priority change order between runs",
    status: "needs-decision",
    risk: "Left as it is, the list looks shuffled each time. Fixing it adds a second sort key, which the plan does not mention.",
    recommendation: "fix",
  },
  { id: "F3", severity: "low", category: "conventions", location: "src/todo.rs:12", summary: "Public field should be a method", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F4",
    severity: "medium",
    category: "plan",
    location: "src/cli/add.rs:17",
    summary: "The flag is --priority, the plan says --prio",
    status: "needs-decision",
    risk: "The code follows the name the repo uses elsewhere. Fixing it would make this flag the odd one out.",
    recommendation: "plan",
  },
  { id: "F5", severity: "low", category: "conventions", location: "src/cli/list.rs:30", summary: "Magic number for column width", status: "left", risk: undefined, recommendation: undefined },
];

const dueDatesPlan: PlanFile[] = [
  {
    path: "openspec/changes/add-due-dates/proposal.md",
    markdown:
      "## Why\n\nTodos have no notion of time. Users cannot say when something is due, so the list cannot show what is late or what comes next.\n\n## What changes\n\n- `todo add` accepts `--due <date>` in ISO format (2026-12-24).\n- `todo list` shows the due date in a new column and marks overdue items.\n- A new `--overdue` filter on the list.\n- The storage file gains an optional `due` field. Files written by older versions still load.\n\n## Out of scope\n\nRelative dates (\"tomorrow\"), reminders and recurring todos.\n\n## Impact\n\n- Affected specs: `todo-add`, `todo-list`.\n- Affected code: the todo entity, the JSON repository, both commands.\n- One new dependency for date parsing.\n",
  },
  {
    path: "openspec/changes/add-due-dates/design.md",
    markdown:
      "## Approach\n\nThe due date is an optional value object on the todo. Parsing happens once, in the command.\n\n## Types & Signatures\n\n```rust\npub struct DueDate(NaiveDate);\n\nimpl Todo {\n    pub fn with_due(self, due: DueDate) -> Self;\n    pub fn is_overdue(&self, today: NaiveDate) -> bool;\n}\n```\n\n## Diagrams\n\n```mermaid\n---\ntitle: Modules the due dates touch\n---\nflowchart LR\n  classDef new fill:#d4f5d4,stroke:#2e7d32\n  classDef changed fill:#fff1c2,stroke:#b58900\n  subgraph domain[domain]\n    due[DueDate]:::new\n    todo[Todo]:::changed\n  end\n  subgraph cli[commands]\n    add[todo add]:::changed\n    list[todo list]:::changed\n  end\n  repo[JSON repository]:::changed\n  add --> todo --> due\n  list --> todo\n  todo --> repo\n```\n\n## Where it changes\n\n| Module | Change |\n| --- | --- |\n| `DueDate` | new |\n| `Todo` | `with_due`, `is_overdue` |\n| JSON repository | optional `due` field |\n\n## Test plan\n\n- A todo with a due date in the past is overdue.\n- A todo without one never is.\n- A storage file without the field still loads.\n",
  },
  {
    path: "openspec/changes/add-due-dates/tasks.md",
    markdown:
      "## Tasks\n\n- [ ] DueDate value object, with its tests\n- [ ] `with_due` and `is_overdue` on the todo\n- [ ] Optional `due` field in the JSON repository\n- [ ] `--due` on `todo add`\n- [ ] Due column and overdue mark on `todo list`\n- [ ] `--overdue` filter\n- [ ] Help text and README\n",
  },
  {
    path: "openspec/changes/add-due-dates/specs/todo-add/spec.md",
    markdown:
      "## ADDED Requirements\n\n### Requirement: Due date on add\n\n`todo add` SHALL accept `--due <date>` in ISO format.\n\n#### Scenario: A valid date\n\n- **WHEN** the user runs `todo add \"pay rent\" --due 2026-12-24`\n- **THEN** the todo is stored with that due date\n\n#### Scenario: An invalid date\n\n- **WHEN** the date does not parse\n- **THEN** the command fails and nothing is stored\n",
  },
];

/** One finished agent session of the sample: its phase, how long it ran and what it cost. */
type Spent = readonly [phase: Phase, seconds: number, costUsd: number];

/** The task with the sessions its agents ran before it ended. */
function worked(fake: FakeTask, ...spent: Spent[]): FakeTask {
  const ended = Date.parse(fake.task.updated_at);
  const sessions = spent.map(([phase, seconds, costUsd], index) => {
    const at = new Date(ended - (spent.length - index) * 60 * 60_000).toISOString();
    return {
      at,
      phase,
      log: `logs/${at.replace(/[-:]/g, "").slice(0, 15)}-${phase}.jsonl`,
      ended: "the agent ended",
      seconds,
      outcome: "done" as const,
      usage: { cost_usd: costUsd, output_tokens: Math.round(costUsd * 4000), cache_write_tokens: Math.round(costUsd * 20000) },
    };
  });
  return { ...fake, sessions };
}

/** A short plan in `openspec/changes/<slug>`: proposal, design, a task list
 * with the tasks given (ticked when true) and one spec. */
function planOf(slug: string, why: string, tasks: [string, boolean][]): PlanFile[] {
  const folder = `openspec/changes/${slug}`;
  const list = tasks.map(([text, done]) => `- [${done ? "x" : " "}] ${text}`).join("\n");
  return [
    { path: `${folder}/proposal.md`, markdown: `## Why\n\n${why}\n\n## What changes\n\n- The smallest change that does it.\n` },
    { path: `${folder}/design.md`, markdown: "## Review\n\n- Extend the existing module; no new dependency.\n\n## Test Plan\n\n- The happy path.\n- An empty input.\n" },
    { path: `${folder}/tasks.md`, markdown: `## Walking skeleton\n\n${list}\n` },
    { path: `${folder}/specs/${slug}/spec.md`, markdown: `## ADDED Requirements\n\n### Requirement: ${why}\n` },
  ];
}

function seeded(task: Partial<Task> & Pick<Task, "slug" | "description" | "phase" | "updated_at">, extra: Partial<FakeTask> = {}): FakeTask {
  const started = !["backlog", "closed", "cancelled"].includes(task.phase);
  return settle({
    questions: [],
    findings: [],
    history: [entry(task.updated_at, "created", "backlog", "backlog")],
    plan_files: [],
    sessions: [],
    attachments: [],
    images: {},
    run_failures: [],
    uncommitted_files: 0,
    pull_request_merged: false,
    asked: false,
    audited: false,
    ...extra,
    task: {
      number: undefined,
      title: undefined,
      title_pending: false,
      auto_build: false,
      blocked: undefined,
      failed_gates: 0,
      failed_checks: undefined,
      problem: undefined,
      pull_request_url: undefined,
      worktree: started ? `~/.factory/worktrees/${task.slug}` : undefined,
      branch: started ? task.slug : undefined,
      plan: undefined,
      waits_on: "nobody",
      agent_running: false,
      agent_started_at: undefined,
      phase_clock: undefined,
      round_cap: undefined,
      open_questions: 0,
      findings_awaiting_decision: 0,
      plan_progress: undefined,
      ...task,
    },
  });
}

function closed(slug: string, description: string, at: string): FakeTask {
  return seeded({ slug, description, phase: "closed", updated_at: at }, { history: [entry(at, "closed", "review", "closed")] });
}

/** A task whose pull request was merged at `at`. */
function merged(slug: string, description: string, pullRequest: string, at: string): FakeTask {
  return seeded(
    { slug, description, phase: "closed", pull_request_url: pullRequest, pull_request_status: { state: "merged", review: "approved", up_to_date: true, checks: [] }, updated_at: at },
    { history: [entry(at, "closed", "review", "closed")] },
  );
}

/** A task whose pull request was closed without a merge at `at`. */
function pullRequestClosed(slug: string, description: string, pullRequest: string, at: string): FakeTask {
  return seeded(
    { slug, description, phase: "closed", pull_request_url: pullRequest, pull_request_status: { state: "closed", review: "none", up_to_date: true, checks: [] }, updated_at: at },
    { history: [entry(at, "pull request closed", "review", "closed")] },
  );
}

/** A task cancelled at `at`. */
function cancelledAt(slug: string, description: string, at: string): FakeTask {
  return seeded({ slug, description, phase: "cancelled", updated_at: at }, { history: [entry(at, "cancelled", "planning", "cancelled")] });
}

function entry(at: string, event: string, from: Phase, to: Phase, note?: string): HistoryEntry {
  return { at, event, from, to, note };
}
