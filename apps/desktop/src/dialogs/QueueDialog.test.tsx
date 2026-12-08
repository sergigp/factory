import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type ProjectBoard, type SchedulerStatus } from "../api/factory";
import type { FakeFactoryOptions } from "../api/fake-factory";
import type { FakeProject } from "../api/fake-project";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { QueueDialog } from "./QueueDialog";

it("should list the tasks at work and the queue in order, each with its project", async () => {
  startNewFake({
    ...onBoard(todoCliWithTwoTasks(), yarrtubeWithATask()),
    scheduler: {
      max_agents: 2, running: [{ project: "todo-cli", task: "export-list-as-json", log: undefined }],
      queue: [queued("todo-cli", "add-due-dates"), queued("yarrtube", "retry-failed-downloads"), queued("api", "fix-login")],
      usage_limit_resets_at: undefined,
    },
  });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  const dialog = screen.getByRole("dialog", { name: "Queue" });
  const waiting = await within(dialog).findByRole("list", { name: "Waiting" });
  expect([
    within(dialog).getByText("Agents take these tasks in this order, across every project").tagName,
    within(within(dialog).getByRole("list", { name: "At work" }))
      .getAllByRole("listitem")
      .map((item) => item.textContent),
    rows(waiting),
  ]).toEqual([
    "P",
    ["todo-cli · A --json flag on the list command, for scripts."],
    [
      "1 todo-cli · Set a due date on a todo and see what is overdue.",
      "2 yarrtube · Retry a failed download three times before giving up.",
      "3 api · fix-login",
    ],
  ]);
});

it("should say which queued tasks are paused or could not start", async () => {
  startNewFake({
    ...onBoard(todoCliWithTwoTasks(), yarrtubeWithATask()),
    scheduler: {
      max_agents: 2, running: [],
      queue: [
        queued("todo-cli", "add-due-dates", { paused: true }),
        queued("yarrtube", "retry-failed-downloads", { problem: "task 'retry-failed-downloads' has no worktree to work in" }),
      ],
      usage_limit_resets_at: undefined,
    },
  });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  expect(rows(await screen.findByRole("list", { name: "Waiting" }))).toEqual([
    "1 todo-cli · Set a due date on a todo and see what is overdue. · Paused",
    "2 yarrtube · Retry a failed download three times before giving up. · Not started: task 'retry-failed-downloads' has no worktree to work in",
  ]);
});

it("should say no task waits if the queue is empty", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: { max_agents: 2, running: [], queue: [], usage_limit_resets_at: undefined } });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  const dialog = screen.getByRole("dialog", { name: "Queue" });
  expect(await within(dialog).findByText("No task waits for an agent.")).toBeInTheDocument();
  expect(within(dialog).queryByRole("list")).not.toBeInTheDocument();
});

it("should open with the focus on the dialog, not on a row", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued() });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  const dialog = screen.getByRole("dialog", { name: "Queue" });
  await within(dialog).findByRole("list", { name: "Waiting" });
  const moves = within(dialog).getAllByRole("button", { name: /^Move .* (up|down)$/ });
  expect([document.activeElement === dialog, moves.some((move) => move === document.activeElement)]).toEqual([true, false]);
});

it("should fail to show the queue if the scheduler cannot be read", async () => {
  startNewFake({ ...onBoard(aFakeProject()), failing: { scheduler: new Error("the factory server at http://lab:7777 does not answer") } });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  expect(await screen.findByText("Could not read the queue: the factory server at http://lab:7777 does not answer")).toBeInTheDocument();
});

it("should move a task where it is dropped", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued() });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);
  const [first, , third] = within(await screen.findByRole("list", { name: "Waiting" })).getAllByRole("listitem");

  fireEvent.dragStart(third!);
  fireEvent.dragOver(first!);
  fireEvent.drop(first!);

  await waitFor(() =>
    expect(rows(screen.getByRole("list", { name: "Waiting" }))).toEqual(["1 todo-cli · c-third", "2 todo-cli · a-first", "3 todo-cli · b-second"]),
  );
});

it("should move a task up", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued() });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  await userEvent.click(await screen.findByRole("button", { name: "Move c-third up" }));

  await waitFor(() =>
    expect(rows(screen.getByRole("list", { name: "Waiting" }))).toEqual(["1 todo-cli · a-first", "2 todo-cli · c-third", "3 todo-cli · b-second"]),
  );
});

it("should move a task down", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued() });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  await userEvent.click(await screen.findByRole("button", { name: "Move a-first down" }));

  await waitFor(() =>
    expect(rows(screen.getByRole("list", { name: "Waiting" }))).toEqual(["1 todo-cli · b-second", "2 todo-cli · a-first", "3 todo-cli · c-third"]),
  );
});

it("should not move the first task up nor the last down", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued() });
  renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);
  await screen.findByRole("list", { name: "Waiting" });

  expect(
    ["Move a-first up", "Move a-first down", "Move c-third up", "Move c-third down"].map((name) =>
      screen.getByRole<HTMLButtonElement>("button", { name }).disabled,
    ),
  ).toEqual([true, false, false, true]);
});

it("should show the refusal and keep the order if a move is refused", async () => {
  startNewFake({ ...onBoard(aFakeProject()), scheduler: threeQueued(), failing: { moveInQueue: new Refusal("task 'b-second' of 'todo-cli' is not in the queue") } });
  const { asked } = renderInApp(<QueueDialog projects={await allProjects()} onClose={() => undefined} />);

  await userEvent.click(await screen.findByRole("button", { name: "Move b-second up" }));

  await waitFor(() =>
    expect(asked.refusals).toEqual([{ title: "The factory refused", detail: "task 'b-second' of 'todo-cli' is not in the queue" }]),
  );
  expect(rows(screen.getByRole("list", { name: "Waiting" }))).toEqual(["1 todo-cli · a-first", "2 todo-cli · b-second", "3 todo-cli · c-third"]);
});

function threeQueued(): SchedulerStatus {
  return {
    max_agents: 2, running: [],
    queue: [queued("todo-cli", "a-first"), queued("todo-cli", "b-second"), queued("todo-cli", "c-third")],
    usage_limit_resets_at: undefined,
  };
}

function queued(project: string, task: string, more: Partial<SchedulerStatus["queue"][number]> = {}): SchedulerStatus["queue"][number] {
  return { project, task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined, ...more };
}

/** The fake's options for a board of `projects`, at `TEST_NOW`. */
function onBoard(...projects: FakeProject[]): FakeFactoryOptions {
  return { projects, clock: fakeClock(TEST_NOW) };
}

/** todo-cli, with a task at work and one waiting for an agent. */
function todoCliWithTwoTasks(): FakeProject {
  return aFakeProject([
    aFakeTask({ slug: "export-list-as-json", description: "A --json flag on the list command, for scripts.", phase: "building", agent_running: true }),
    aFakeTask({ slug: "add-due-dates", description: "Set a due date on a todo and see what is overdue.", phase: "building" }),
  ]);
}

/** yarrtube, with a task waiting for an agent. */
function yarrtubeWithATask(): FakeProject {
  return aFakeProject([aFakeTask({ slug: "retry-failed-downloads", description: "Retry a failed download three times before giving up.", phase: "planning" })], {
    name: "yarrtube",
    repository: "~/dev/personal/yarrtube",
  });
}

/** Every project of the fake's board. */
function allProjects(): Promise<ProjectBoard[]> {
  return theFake().board();
}

/** Each queued row as "<place> <what it says>". */
function rows(list: HTMLElement): string[] {
  return within(list)
    .getAllByRole("listitem")
    .map((item) => `${item.querySelector(".queue-place")?.textContent} ${item.querySelector(".queue-task")?.textContent}`);
}
