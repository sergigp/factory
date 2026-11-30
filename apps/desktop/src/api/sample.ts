import type { Board, Task } from "./board";

function task(overrides: Partial<Task> & Pick<Task, "slug" | "description" | "phase">): Task {
  return {
    needs_human: null,
    failed_gates: 0,
    round_cap: null,
    reported: null,
    pull_request_url: null,
    worktree: null,
    branch: null,
    waits_on: "agent",
    note: null,
    comment: null,
    next_steps: [],
    updated_at: "2026-11-30T09:00:00+00:00",
    ...overrides,
  };
}

/** A board with one task in most situations, to work on the screens in a
 * browser without the app's back end. */
export const sampleBoard: Board = {
  phases: [
    "backlog",
    "planning",
    "ready-for-development",
    "building",
    "verification",
    "publishing",
    "ready-to-review",
    "merged",
    "deployed",
    "cancelled",
  ],
  projects: [
    {
      name: "api",
      repository: "/Users/me/dev/work/api",
      error: null,
      tasks: [
        task({
          slug: "rate-limit-by-key",
          description: "Rate limit requests per API key",
          phase: "verification",
          needs_human: "2 findings need a decision",
          waits_on: "human",
          round_cap: 2,
          branch: "rate-limit-by-key",
          next_steps: ["factory answer rate-limit-by-key"],
        }),
        task({
          slug: "paginate-audit-log",
          description: "Paginate the audit log endpoint",
          phase: "building",
          failed_gates: 1,
          round_cap: 2,
          branch: "paginate-audit-log",
        }),
      ],
    },
    {
      name: "todo-cli",
      repository: "/Users/me/dev/personal/todo-cli",
      error: null,
      tasks: [
        task({
          slug: "export-as-json",
          description: "Export the list as JSON",
          phase: "backlog",
          waits_on: "human",
          next_steps: ["factory plan export-as-json"],
        }),
        task({
          slug: "due-dates",
          description: "Add due dates to todos, with a filter for overdue ones",
          phase: "ready-for-development",
          waits_on: "human",
          branch: "due-dates",
          next_steps: ["factory approve due-dates", 'factory feedback due-dates "<text>"'],
        }),
        task({
          slug: "edit-todo",
          description: "Edit the text of a todo",
          phase: "ready-to-review",
          waits_on: "reviewer",
          branch: "edit-todo",
          pull_request_url: "https://github.com/me/todo-cli/pull/4",
        }),
        task({
          slug: "remove-todo",
          description: "Remove a todo from the list",
          phase: "deployed",
          waits_on: "nobody",
          pull_request_url: "https://github.com/me/todo-cli/pull/3",
        }),
        task({
          slug: "mark-todo-done",
          description: "Mark a todo as done",
          phase: "deployed",
          waits_on: "nobody",
          pull_request_url: "https://github.com/me/todo-cli/pull/1",
        }),
        task({
          slug: "colour-output",
          description: "Colour the list output",
          phase: "cancelled",
          waits_on: "nobody",
        }),
      ],
    },
  ],
};
