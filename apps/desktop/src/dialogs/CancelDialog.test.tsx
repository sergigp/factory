import { screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { CancelDialog } from "./CancelDialog";

it("should say what cancelling a started task does", async () => {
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
  theFake().setTitle("todo-cli", "archive-done-todos", "Archive done todos");
  renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => undefined} />);
  const dialog = screen.getByRole("dialog", { name: "Cancel this task?" });

  expect(dialog).toHaveTextContent("Archive done todos · in Backlog");
});

it("should say what cancelling a task with a pull request does", async () => {
  const user = await renderApp();

  const dialog = await askToCancel(user, "A --sort created option on the list command.");

  expect(within(dialog).getAllByRole("listitem").map((item) => item.textContent)).toEqual([
    "Its worktree is removed.",
    "Its branch sort-by-created-date is kept, so committed work can be recovered.",
    "Its pull request is closed.",
  ]);
});

it("should cancel a task with no worktree naming no branch", async () => {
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
  let closed = false;
  const { asked } = renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => (closed = true)} />);

  await userEvent.click(screen.getByRole("button", { name: "Cancel task" }));

  await waitFor(() => expect([asked.notices, closed]).toEqual([["Cancelled."], true]));
});

it("should ask before discarding uncommitted work", async () => {
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  expect(await within(dialog).findByRole("alert")).toHaveTextContent("The worktree has uncommitted work. Cancelling deletes it.");
  expect(within(dialog).getByRole("button", { name: "Cancel task" })).toBeDisabled();
  expect((await boardTask("shell-completions")).phase).toEqual("building");
});

it("should cancel a task discarding its uncommitted work if told to", async () => {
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
  theFake().refuse("cancel", new Refusal("the task is locked by another command"));
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Cancel task" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(dialog).not.toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should keep the task", async () => {
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Keep the task" }));

  expect(dialog).not.toBeInTheDocument();
  expect((await boardTask("shell-completions")).phase).toEqual("building");
});

it("should open the worktree in VS Code, to commit what is worth keeping", async () => {
  const window = fakeDesktopWindow();
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Open worktree" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/shell-completions"]));
  expect(dialog).toBeInTheDocument();
});

it("should say in the dialog if the system fails to open the worktree", async () => {
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const user = await renderApp();
  const dialog = await askToCancel(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(within(dialog).getByRole("button", { name: "Open worktree" }));

  expect(await within(dialog).findByRole("status")).toHaveTextContent("no application handles vscode: links");
});

it("should offer no worktree to open if the task has none", async () => {
  renderInApp(<CancelDialog task={await boardTask("archive-done-todos")} onClose={() => undefined} />);

  expect(screen.queryByRole("button", { name: "Open worktree" })).not.toBeInTheDocument();
});

async function askToCancel(user: UserEvent, description: string): Promise<HTMLElement> {
  await openTask(user, description);
  await user.click(screen.getByRole("button", { name: "Cancel task" }));
  return screen.getByRole("dialog", { name: "Cancel this task?" });
}
