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

  expect(await screen.findByTitle(waiting.task.description)).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(screenShown()).toEqual({ boardTabs: false, backToBoard: true });
});

it("should stay where it is if the notification's project is no longer on the board", async () => {
  startNewFake(onTodoCliAndYarrtube());
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await user.click(screen.getByRole("button", { name: "New task" }));

  act(() => notifications.click({ project: "gone", task: "fix-dates" }));

  expect(await screen.findByRole("status")).toHaveTextContent("gone is no longer on the board.");
  expect(screen.getByRole("dialog", { name: "New task" })).toHaveTextContent("In todo-cli");
  expect(screenShown()).toEqual({ boardTabs: true, backToBoard: false });
});

it("should open a project's board from a readiness notification", async () => {
  startNewFake(onTodoCliAndYarrtube(aFakeTask({ slug: "retry-failed-downloads", description: "Retry a failed download." })));
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await openTask(user, CONFIG_FILE.task.description);

  act(() => notifications.click({ project: "yarrtube", task: undefined }));

  expect(await screen.findByRole("button", { name: "yarrtube" })).toBeInTheDocument();
  expect(screenShown()).toEqual({ boardTabs: true, backToBoard: false });
});

/** todo-cli's one task, being planned. */
const CONFIG_FILE = aFakeTask({ slug: "config-file-support", description: "Read defaults from a config file.", phase: "planning" });

/** todo-cli with `CONFIG_FILE`, and yarrtube with `tasks`. */
function onTodoCliAndYarrtube(...tasks: FakeTask[]): FakeFactoryOptions {
  return {
    projects: [aFakeProject([CONFIG_FILE]), aFakeProject(tasks, { name: "yarrtube", repository: "~/dev/personal/yarrtube" })],
    clock: fakeClock(TEST_NOW),
  };
}

/** Which screen is shown: only the board has its screen tabs, and only a
 * task screen opened from the board a way back to it. */
function screenShown(): { boardTabs: boolean; backToBoard: boolean } {
  return {
    boardTabs: screen.queryByRole("navigation", { name: "Screens" }) !== null,
    backToBoard: screen.queryByRole("button", { name: "Board", current: false }) !== null,
  };
}
