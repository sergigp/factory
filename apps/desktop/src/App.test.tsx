import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { App } from "./App";
import { Refusal } from "./api/factory";
import { boardTask, theFake } from "./test-support/fake-board";
import { openTask, renderApp } from "./test-support/render-app";
import { renderWithFactory } from "./test-support/render-with-factory";

afterEach(() => {
  vi.useRealTimers();
});

it("should show the first project's board once loaded", async () => {
  renderWithFactory(<App notifier={null} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
  expect(await screen.findByRole("button", { name: "todo-cli" })).toBeInTheDocument();
  expect(await screen.findByRole("heading", { name: "Needs you" })).toBeInTheDocument();
});

it("should fail to show the board if the factory cannot be reached, with the settings at hand", async () => {
  theFake().refuse("board", new Error("the factory server at http://127.0.0.1:7777 does not answer"));
  const user = userEvent.setup();
  renderWithFactory(<App notifier={null} />);

  expect(await screen.findByText("Could not load the board: the factory server at http://127.0.0.1:7777 does not answer")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Settings" }));

  expect(screen.getByRole("dialog", { name: "Settings" })).toBeInTheDocument();
});

it("should go to a task and back to the board", async () => {
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");
  const onTask = screen.getByRole("heading", { level: 2, name: "Your verdict" });
  await user.click(screen.getByRole("button", { name: "Board" }));

  expect(onTask).not.toBeInTheDocument();
  expect(await screen.findByRole("heading", { name: "Needs you" })).toBeInTheDocument();
});

it("should switch project and show its board", async () => {
  theFake().setScheduler(EMPTY_QUEUE);
  const user = await renderApp();

  await user.click(await screen.findByRole("button", { name: "1 waiting in yarrtube" }));

  expect(screen.getByRole("button", { name: "yarrtube" })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Needs you" })).getAllByRole("article")).toHaveLength(1);
});

it("should go back to the board when switching project from a task", async () => {
  const user = await renderApp();
  await openTask(user, "Set a due date on a todo and see what is overdue.");
  await user.click(screen.getByRole("button", { name: "Board" }));

  await user.click(screen.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /dotfiles/ }));

  expect(screen.getByRole("heading", { name: "No tasks in dotfiles yet" })).toBeInTheDocument();
});

it("should say a refusal in the factory's words, until dismissed", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();

  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  const alert = await screen.findByRole("alert");

  expect(Array.from(alert.querySelectorAll("p")).map((line) => line.textContent)).toEqual([
    "The factory refused",
    "project 'todo-cli' is paused",
  ]);
  await user.click(within(alert).getByRole("button", { name: "Dismiss" }));
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

it("should copy the factory's words of a refusal", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();

  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await user.click(within(await screen.findByRole("alert")).getByRole("button", { name: "Copy" }));

  expect(await navigator.clipboard.readText()).toEqual("project 'todo-cli' is paused");
});

it("should say a refusal it knows in its own words, with nothing to copy", async () => {
  theFake().refuse("run", new Refusal("the worktree has 1 uncommitted file(s)", "work-would-be-lost"));
  theFake().setScheduler(EMPTY_QUEUE);
  const user = await renderApp();
  await user.click(await screen.findByRole("button", { name: "1 waiting in yarrtube" }));

  await user.click(screen.getByRole("button", { name: "Start agent" }));
  const alert = await screen.findByRole("alert");

  expect(within(alert).getAllByRole("button").map((button) => button.textContent)).toEqual(["Dismiss"]);
  expect(alert).toHaveTextContent("The task's worktree has uncommitted work that would be lost.");
});

it("should forget a refusal once a move goes through", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await screen.findByRole("alert");

  theFake().allow("plan");
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);

  await waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument());
});

it("should not carry a refusal into a dialog", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await screen.findByRole("alert");

  await user.click(screen.getByRole("button", { name: "New task" }));

  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

it("should open the queue dialog from the board's queue section", async () => {
  const user = await renderApp();

  await user.click(await within(await screen.findByRole("region", { name: "Queue" })).findByRole("button", { name: "Whole queue" }));

  expect(screen.getByRole("dialog", { name: "Queue" })).toBeInTheDocument();
  expect(await within(screen.getByRole("dialog", { name: "Queue" })).findByRole("heading", { name: "Waiting" })).toBeInTheDocument();
});

it("should say what happened in passing, for a few seconds", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  theFake().setTask("todo-cli", "sort-by-created-date", { phase: "merging", blocked: "merge failed: Head branch was modified", waits_on: "human" });
  const user = await renderApp(userEvent.setup({ advanceTimers: vi.advanceTimersByTime }));
  await openTask(user, "A --sort created option on the list command.");

  await user.click(screen.getByRole("button", { name: "Close if merged" }));
  const notice = (await screen.findByText("Not merged yet. Merge the pull request on GitHub, then close the task.")).closest('[role="status"]')!;
  // The notice's timer starts in an effect, which may still be pending.
  await act(() => Promise.resolve());
  act(() => {
    vi.advanceTimersByTime(3800);
  });
  const shownBefore = notice.isConnected;
  act(() => {
    vi.advanceTimersByTime(400);
  });

  expect(notice).toHaveTextContent("Not merged yet. Merge the pull request on GitHub, then close the task.");
  expect([shownBefore, notice.isConnected]).toEqual([true, false]);
});

it("should update the board when a task changes", async () => {
  await renderApp();

  await theFake().plan("todo-cli", "archive-done-todos");

  await waitFor(() => expect(within(notStarted()).getAllByRole("listitem")).toHaveLength(2));
  expect((await boardTask("archive-done-todos")).phase).toEqual("planning");
});

/** The scheduler with nobody waiting for an agent: the tasks it would queue wait on the human. */
const EMPTY_QUEUE = { max_agents: 2, running: [], queue: [], usage_limit_resets_at: null };

function notStarted(): HTMLElement {
  return screen.getByRole("region", { name: "Not started" });
}
