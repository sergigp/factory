import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { App } from "./App";
import { Refusal, type SchedulerStatus } from "./api/factory";
import type { FakeFactoryOptions } from "./api/fake-factory";
import type { FakeProject } from "./api/fake-project";
import type { FakeTask } from "./api/fake-task";
import { boardTask, startNewFake, TEST_NOW, theFake } from "./test-support/fake-board";
import { fakeClock } from "./test-support/fake-clock";
import { aFakeProject } from "./test-support/fake-project-builder";
import { aFakeTask } from "./test-support/fake-task-builder";
import { openTask, renderApp } from "./test-support/render-app";
import { renderWithFactory } from "./test-support/render-with-factory";

afterEach(() => {
  vi.useRealTimers();
});

it("should show the first project's board once loaded", async () => {
  startNewFake(onTheBoard([aFakeProject([aPlannedTask()]), yarrtube()]));
  renderWithFactory(<App notifier={undefined} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
  expect(await screen.findByRole("button", { name: "todo-cli" })).toBeInTheDocument();
  expect(await screen.findByRole("heading", { name: "Needs you" })).toBeInTheDocument();
});

it("should fail to show the board if the factory cannot be reached, with the settings at hand", async () => {
  startNewFake({ ...onTheBoard([aFakeProject()]), failing: { board: new Error("the factory server at http://127.0.0.1:7777 does not answer") } });
  const user = userEvent.setup();
  renderWithFactory(<App notifier={undefined} />);

  expect(await screen.findByText("Could not load the board: the factory server at http://127.0.0.1:7777 does not answer")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Settings" }));

  expect(screen.getByRole("dialog", { name: "Settings" })).toBeInTheDocument();
});

it("should go to a task and back to the board", async () => {
  const planned = aPlannedTask();
  startNewFake(onTheBoard([aFakeProject([planned])]));
  const user = await renderApp();

  await openTask(user, planned.task.description);
  const onTask = screen.getByRole("heading", { level: 2, name: "Your verdict" });
  await user.click(screen.getByRole("button", { name: "‹ Board" }));

  expect(onTask).not.toBeInTheDocument();
  expect(await screen.findByRole("heading", { name: "Needs you" })).toBeInTheDocument();
});

it("should switch project and show its board", async () => {
  const other = yarrtube();
  startNewFake({ ...onTheBoard([aFakeProject([aPlannedTask()]), other]), scheduler: EMPTY_QUEUE });
  const user = await renderApp();

  await user.click(await screen.findByRole("button", { name: `${other.tasks.length} waiting in yarrtube` }));

  expect(screen.getByRole("button", { name: "yarrtube" })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Needs you" })).getAllByRole("article")).toHaveLength(other.tasks.length);
});

it("should go back to the board when switching project from a task", async () => {
  const planned = aPlannedTask();
  startNewFake(onTheBoard([aFakeProject([planned]), aFakeProject([], { name: "dotfiles", repository: "~/dev/personal/dotfiles" })]));
  const user = await renderApp();
  await openTask(user, planned.task.description);
  await user.click(screen.getByRole("button", { name: "‹ Board" }));

  await user.click(screen.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /dotfiles/ }));

  expect(screen.getByRole("heading", { name: "No tasks in dotfiles yet" })).toBeInTheDocument();
});

it("should say a refusal in the factory's words, until dismissed", async () => {
  startNewFake(refusingToPlan());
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
  startNewFake(refusingToPlan());
  const user = await renderApp();

  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await user.click(within(await screen.findByRole("alert")).getByRole("button", { name: "Copy" }));

  expect(await navigator.clipboard.readText()).toEqual("project 'todo-cli' is paused");
});

it("should say a refusal it knows in its own words, with nothing to copy", async () => {
  startNewFake({
    ...onTheBoard([aFakeProject([aBacklogTask("archive-done-todos")]), yarrtube()]),
    scheduler: EMPTY_QUEUE,
    failing: { run: new Refusal("the worktree has 1 uncommitted file(s)", "work-would-be-lost") },
  });
  const user = await renderApp();
  await user.click(await screen.findByRole("button", { name: "1 waiting in yarrtube" }));

  await user.click(screen.getByRole("button", { name: "Start agent" }));
  const alert = await screen.findByRole("alert");

  expect(within(alert).getAllByRole("button").map((button) => button.textContent)).toEqual(["Dismiss"]);
  expect(alert).toHaveTextContent("The task's worktree has uncommitted work that would be lost.");
});

it("should forget a refusal once a move goes through", async () => {
  startNewFake(refusingToPlan());
  const user = await renderApp();
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await screen.findByRole("alert");

  theFake().allow("plan");
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);

  await waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument());
});

it("should not carry a refusal into a dialog", async () => {
  startNewFake(refusingToPlan());
  const user = await renderApp();
  await user.click(within(notStarted()).getAllByRole("button", { name: "Plan" })[0]!);
  await screen.findByRole("alert");

  await user.click(screen.getByRole("button", { name: "New task" }));

  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

it("should open the queue dialog from the board's queue section", async () => {
  startNewFake(onTheBoard([aFakeProject([aFakeTask({ slug: "todo-notes", phase: "planning", plan: "openspec/changes/todo-notes" })])]));
  const user = await renderApp();

  await user.click(await within(await screen.findByRole("region", { name: "Queue" })).findByRole("button", { name: "Whole queue" }));

  expect(screen.getByRole("dialog", { name: "Queue" })).toBeInTheDocument();
  expect(await within(screen.getByRole("dialog", { name: "Queue" })).findByRole("heading", { name: "Waiting" })).toBeInTheDocument();
});

it("should say what happened in passing, for a few seconds", async () => {
  const failed = "merge failed: Head branch was modified";
  const merging = aFakeTask(
    { slug: "sort-by-created-date", description: "A --sort created option on the list command.", phase: "merging", blocked: failed, pull_request_url: "https://github.com/sample/todo-cli/pull/40" },
    { history: [{ at: "2026-12-09T10:00:00.000Z", event: "needs-human", from: "merging", to: "merging", note: failed }] },
  );
  startNewFake(onTheBoard([aFakeProject([merging])]));
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const user = await renderApp(userEvent.setup({ advanceTimers: vi.advanceTimersByTime }));
  await openTask(user, merging.task.description);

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
  const backlog = ["archive-done-todos", "colour-output-by-priority", "share-a-list"].map((slug) => aBacklogTask(slug));
  startNewFake(onTheBoard([aFakeProject(backlog)]));
  await renderApp();

  await theFake().plan("todo-cli", "archive-done-todos");

  await waitFor(() => expect(within(notStarted()).getAllByRole("listitem")).toHaveLength(backlog.length - 1));
  expect((await boardTask("archive-done-todos")).phase).toEqual("planning");
});

/** The scheduler with nobody waiting for an agent: the tasks it would queue wait on the human. */
const EMPTY_QUEUE: SchedulerStatus = { max_agents: 2, running: [], queue: [], usage_limit_resets_at: undefined };

function notStarted(): HTMLElement {
  return screen.getByRole("region", { name: "Not started" });
}

/** The fake's options for a board of `projects`, at `TEST_NOW`. */
function onTheBoard(projects: FakeProject[]): FakeFactoryOptions {
  return { projects, clock: fakeClock(TEST_NOW) };
}

/** A board with a task not started, whose planning the factory refuses. */
function refusingToPlan(): FakeFactoryOptions {
  return { ...onTheBoard([aFakeProject([aBacklogTask("archive-done-todos")])]), failing: { plan: new Refusal("project 'todo-cli' is paused") } };
}

function aBacklogTask(slug: string): FakeTask {
  return aFakeTask({ slug, description: `Do ${slug}.`, phase: "backlog" });
}

/** A task whose plan waits for the human's verdict. */
function aPlannedTask(): FakeTask {
  return aFakeTask(
    { slug: "add-due-dates", description: "Set a due date on a todo and see what is overdue.", phase: "ready-to-build", plan: "openspec/changes/add-due-dates" },
    { asked: true, history: [{ at: "2026-12-09T10:00:00.000Z", event: "done", from: "planning", to: "ready-to-build", note: "checks passed" }] },
  );
}

/** The project yarrtube, with a task waiting for an agent to plan it. */
function yarrtube(): FakeProject {
  const waiting = aFakeTask({ slug: "retry-failed-downloads", description: "Retry a failed download three times before giving up.", phase: "planning" });
  return aFakeProject([waiting], { name: "yarrtube", repository: "~/dev/personal/yarrtube" });
}
