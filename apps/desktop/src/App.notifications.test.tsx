import { act, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { FakeFactoryOptions } from "./api/fake-factory";
import type { FakeTask } from "./api/fake-task";
import { startNewFake, TEST_NOW } from "./test-support/fake-board";
import { fakeClock } from "./test-support/fake-clock";
import { aFakeProject } from "./test-support/fake-project-builder";
import { aFakeTask } from "./test-support/fake-task-builder";
import { fakeNotifier } from "./test-support/fake-notifier";
import { openTask, renderApp } from "./test-support/render-app";

it("should open the task of a notification clicked, closing any dialog", async () => {
  const waiting = aFakeTask({ slug: "retry-failed-downloads", description: "Retry a failed download three times before giving up.", phase: "planning" });
  startNewFake(onTodoCliAndYarrtube(waiting));
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await user.click(screen.getByRole("button", { name: "New task" }));

  act(() => notifications.click({ project: "yarrtube", task: "retry-failed-downloads" }));

  expect(await screen.findByRole("button", { name: "Board" })).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(await screen.findByTitle(waiting.task.description)).toBeInTheDocument();
});

it("should stay where it is if the notification's project is no longer on the board", async () => {
  startNewFake(onTodoCliAndYarrtube());
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await user.click(screen.getByRole("button", { name: "New task" }));

  act(() => notifications.click({ project: "gone", task: "fix-dates" }));

  expect(await screen.findByRole("status")).toHaveTextContent("gone is no longer on the board.");
  expect(screen.getByRole("dialog", { name: "New task" })).toHaveTextContent("In todo-cli");
  expect(screen.queryByRole("button", { name: "Board" })).not.toBeInTheDocument();
});

it("should open a project's board from a readiness notification", async () => {
  const blocked = aBlockedTask("config-file-support", "Read defaults from a config file in the home directory.");
  startNewFake({ projects: [aFakeProject([blocked]), aFakeProject([aBlockedTask("retry-failed-downloads", "Retry a failed download.")], { name: "yarrtube", repository: "~/dev/personal/yarrtube" })], clock: fakeClock(TEST_NOW) });
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await openTask(user, blocked.task.description);

  act(() => notifications.click({ project: "yarrtube", task: undefined }));

  expect(await screen.findByRole("button", { name: "yarrtube" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Board" })).not.toBeInTheDocument();
});

/** todo-cli with a task waiting on the human, and yarrtube with `tasks`. */
function onTodoCliAndYarrtube(...tasks: FakeTask[]): FakeFactoryOptions {
  return {
    projects: [aFakeProject([aBlockedTask("config-file-support", "Read defaults from a config file.")]), aFakeProject(tasks, { name: "yarrtube", repository: "~/dev/personal/yarrtube" })],
    clock: fakeClock(TEST_NOW),
  };
}

/** A task the planner stopped with questions for the human. */
function aBlockedTask(slug: string, description: string): FakeTask {
  const blocked = "the planner has questions";
  return aFakeTask({ slug, description, phase: "planning", blocked }, { history: [{ at: "2026-12-09T11:00:00.000Z", event: "needs-human", from: "planning", to: "planning", note: blocked }] });
}
