import { act, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { theFake } from "./test-support/fake-board";
import { fakeNotifier } from "./test-support/fake-notifier";
import { openTask, renderApp } from "./test-support/render-app";

it("should open the task of a notification clicked, closing any dialog", async () => {
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await user.click(screen.getByRole("button", { name: "New task" }));

  act(() => notifications.click({ project: "yarrtube", task: "retry-failed-downloads" }));

  expect(await screen.findByRole("button", { name: "Board" })).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(await screen.findByTitle("Retry a failed download three times before giving up.")).toBeInTheDocument();
});

it("should stay where it is if the notification's project is no longer on the board", async () => {
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await user.click(screen.getByRole("button", { name: "New task" }));

  act(() => notifications.click({ project: "gone", task: "fix-dates" }));

  expect(await screen.findByRole("status")).toHaveTextContent("gone is no longer on the board.");
  expect(screen.getByRole("dialog", { name: "New task" })).toHaveTextContent("In todo-cli");
  expect(screen.queryByRole("button", { name: "Board" })).not.toBeInTheDocument();
});

it("should open a project's board from a readiness notification", async () => {
  theFake().setScheduler({ max_agents: 2, running: [], queue: [], usage_limit_resets_at: null });
  const notifications = fakeNotifier();
  const user = await renderApp(userEvent.setup(), notifications.notifier);
  await openTask(user, "Read defaults from a config file in the home directory.");

  act(() => notifications.click({ project: "yarrtube", task: null }));

  expect(await screen.findByRole("button", { name: "yarrtube" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Board" })).not.toBeInTheDocument();
});
