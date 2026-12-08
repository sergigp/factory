import { screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type HistoryEntry } from "../api/factory";
import type { FakeFactoryOptions } from "../api/fake-factory";
import type { FakeTask } from "../api/fake-task";
import { boardTask, startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { CancelDialog } from "./CancelDialog";

it("should say what cancelling a started task does", async () => {
  onBoardWith(withUncommittedWork());
  const user = await renderApp();

  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  expect(dialog).toHaveTextContent("Generate shell completions for bash, zsh and fish. · in Building");
  expect(within(dialog).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
    "Its worktree is removed.",
    "Its branch shell-completions is kept, so committed work can be recovered.",
    "It has no pull request to close.",
  ]);
});

it("should say the agent at work is stopped", async () => {
  onBoardWith(withItsAgentAtWork());
  const running = await boardTask("export-list-as-json");
  const items = () => within(screen.getByRole("dialog", { name: "Cancel this task?" })).getAllByRole("listitem").map((item) => item.textContent);

  const { unmount } = renderInApp(<CancelDialog task={running} onClose={() => undefined} />);
  const atWork = items();
  unmount();
  renderInApp(<CancelDialog task={{ ...running, agent_running: false }} onClose={() => undefined} />);

  expect([atWork, items()]).toEqual([
    [
      "The agent at work on it is stopped.",
      "Its worktree is removed.",
      "Its branch export-list-as-json is kept, so committed work can be recovered.",
      "It has no pull request to close.",
    ],
    ["Its worktree is removed.", "Its branch export-list-as-json is kept, so committed work can be recovered.", "It has no pull request to close."],
  ]);
});

it("should name the task by its title in the subtitle", async () => {
  onBoardWith(inTheBacklog());
  theFake().setTitle("todo-cli", "archive-done-todos", "Archive done todos");
  renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => undefined} />);
  const dialog = screen.getByRole("dialog", { name: "Cancel this task?" });

  expect(dialog).toHaveTextContent("Archive done todos · in Backlog");
});

it("should say what cancelling a task with a pull request does", async () => {
  onBoardWith(inReview());
  const user = await renderApp();

  const dialog = await askToCancel(user, "A --sort created option on the list command.");

  expect(within(dialog).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
    "Its worktree is removed.",
    "Its branch sort-by-created-date is kept, so committed work can be recovered.",
    "Its pull request is closed.",
  ]);
});

it("should cancel a task with no worktree naming no branch", async () => {
  onBoardWith(inTheBacklog());
  renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => undefined} />);
  const dialog = screen.getByRole("dialog", { name: "Cancel this task?" });

  expect(within(dialog).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
    "It has no worktree yet, so nothing is removed.",
    "It has no pull request to close.",
  ]);
  await userEvent.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  await waitFor(async () => expect((await boardTask("archive-done-todos")).phase).toEqual("cancelled"));
});

it("should say a task with no branch is cancelled and close", async () => {
  onBoardWith(inTheBacklog());
  let closed = false;
  const { asked } = renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => (closed = true)} />);

  await userEvent.click(screen.getByRole("button", { name: "Cancel task" }));

  await waitFor(() => expect([asked.notices, closed]).toEqual([["Cancelled."], true]));
});

it("should ask before discarding uncommitted work", async () => {
  onBoardWith(withUncommittedWork());
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  expect(await within(dialog).findByRole("alert")).toHaveTextContent("The worktree has uncommitted work. Cancelling deletes it.");
  expect(within(dialog).getByRole("button", { name: "Cancel task" })).toBeDisabled();
  expect((await boardTask("shell-completions")).phase).toEqual("building");
});

it("should cancel a task discarding its uncommitted work if told to", async () => {
  onBoardWith(withUncommittedWork());
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");
  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));
  await within(dialog).findByRole("alert");

  await user.click(within(dialog).getByRole("checkbox", { name: "Discard the uncommitted work" }));
  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  expect(await screen.findByText("Cancelled. The branch shell-completions is kept.")).toHaveRole("status");
  expect((await boardTask("shell-completions")).phase).toEqual("cancelled");
});

it("should fail to cancel if the factory refuses for another reason, outside the dialog", async () => {
  onBoardWith(withUncommittedWork(), { failing: { cancel: new Refusal("the task is locked by another command") } });
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(dialog).not.toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should keep the task", async () => {
  onBoardWith(withUncommittedWork());
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Keep the task" }));

  expect(dialog).not.toBeInTheDocument();
  expect((await boardTask("shell-completions")).phase).toEqual("building");
});

it("should open the worktree in VS Code, to commit what is worth keeping", async () => {
  onBoardWith(withUncommittedWork());
  const window = fakeDesktopWindow();
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Open worktree" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/shell-completions"]));
  expect(dialog).toBeInTheDocument();
});

it("should say in the dialog if the system fails to open the worktree", async () => {
  onBoardWith(withUncommittedWork());
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Open worktree" }));

  expect(await within(dialog).findByRole("status")).toHaveTextContent("no application handles vscode: links");
});

it("should offer no worktree to open if the task has none", async () => {
  onBoardWith(inTheBacklog());
  renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => undefined} />);

  expect(screen.queryByRole("button", { name: "Open worktree" })).not.toBeInTheDocument();
});

async function askToCancel(user: UserEvent, description: string): Promise<HTMLElement> {
  await openTask(user, description);
  await user.click(screen.getByRole("button", { name: "Cancel task" }));
  return screen.getByRole("dialog", { name: "Cancel this task?" });
}

/** The task was added: the activity the task screen shows. */
const CREATED: HistoryEntry = { at: "2026-12-04T11:00:00.000Z", event: "created", from: "backlog", to: "backlog", note: undefined };

/** A new fake at `TEST_NOW` whose project todo-cli holds only `task`. */
function onBoardWith(task: FakeTask, options: Partial<FakeFactoryOptions> = {}): void {
  startNewFake({ projects: [aFakeProject([task])], clock: fakeClock(TEST_NOW), ...options });
}

/** A task in the backlog: no worktree, no branch, no pull request. */
function inTheBacklog(): FakeTask {
  return aFakeTask({ slug: "archive-done-todos", description: "Move finished todos out of the main list into an archive file." });
}

/** A task stopped in building, whose worktree holds two files not committed. */
function withUncommittedWork(): FakeTask {
  return aFakeTask(
    {
      slug: "shell-completions",
      description: "Generate shell completions for bash, zsh and fish.",
      phase: "building",
      blocked: "gate failed: lint",
      worktree: "~/.factory/worktrees/shell-completions",
      branch: "shell-completions",
    },
    { uncommitted_files: 2, history: [CREATED] },
  );
}

/** A task in building with its agent at work. */
function withItsAgentAtWork(): FakeTask {
  return aFakeTask({
    slug: "export-list-as-json",
    description: "A --json flag on the list command, for scripts.",
    phase: "building",
    agent_running: true,
    worktree: "~/.factory/worktrees/export-list-as-json",
    branch: "export-list-as-json",
  });
}

/** A task whose pull request is open. */
function inReview(): FakeTask {
  return aFakeTask(
    {
      slug: "sort-by-created-date",
      description: "A --sort created option on the list command.",
      phase: "review",
      pull_request_url: "https://github.com/o/r/pull/14",
      worktree: "~/.factory/worktrees/sort-by-created-date",
      branch: "sort-by-created-date",
    },
    { history: [CREATED] },
  );
}
