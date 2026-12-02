import { screen, within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { READY, theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { TaskScreen } from "./TaskScreen";

it("should show the task, where it stands and its phases", async () => {
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");

  expect(screen.getByTitle("Set a due date on a todo and see what is overdue.")).toBeInTheDocument();
  expect(screen.getByText("Waiting on you", { selector: ".topbar span" })).toBeInTheDocument();
  expect(phases()).toEqual([
    ["Backlog", "past"],
    ["Planning", "past"],
    ["Ready to build", "current"],
    ["Building", ""],
    ["Verification", ""],
    ["Publishing", ""],
    ["Published", ""],
    ["Closed", ""],
  ]);
});

it("should walk through what waits on you", async () => {
  const user = await renderApp();
  await openTask(user, "Read defaults from a config file in the home directory.");
  const steps = [screen.getByText(/waiting on you$/).textContent];
  const next = async () => {
    await user.click(screen.getByRole("button", { name: "Next" }));
    await screen.findByRole("heading", { name: "History" });
    steps.push(screen.getByText(/waiting on you$/).textContent);
  };

  await next();
  await next();
  await next();
  await next();

  expect(steps).toEqual(["1 of 4 waiting on you", "2 of 4 waiting on you", "3 of 4 waiting on you", "4 of 4 waiting on you", "1 of 4 waiting on you"]);
  expect(screen.getByTitle("Read defaults from a config file in the home directory.")).toBeInTheDocument();
});

it("should go to the first task waiting from one that does not wait", async () => {
  const user = await renderApp();
  await openTask(user, "A --json flag on the list command, for scripts.");

  expect(screen.queryByText(/waiting on you$/)).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Next" }));

  expect(await screen.findByTitle("Read defaults from a config file in the home directory.")).toBeInTheDocument();
});

it("should show where a task stands while an agent works on it", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");

  expect(screen.getByRole("heading", { level: 1, name: "Agent is building" })).toBeInTheDocument();
  expect(screen.getByText("This page updates when the agent is done.")).toBeInTheDocument();
  expect(screen.getByText("Agent is building", { selector: ".topbar span" })).toBeInTheDocument();
  const questions = screen.getByRole("heading", { name: "Questions · 1" }).closest("section");
  expect(questions).toHaveTextContent("Q1Which date formats should --due accept?ISO dates only (2026-12-24).");
  expect(screen.getByRole("tablist", { name: "Plan files" })).toBeInTheDocument();
});

it("should show the findings of a task verified", async () => {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "leave" }, comment: "" });
  const user = await renderApp();

  await openTask(user, "Give each todo a priority and sort by it.");

  const findings = screen.getByRole("heading", { name: "Findings of verification · 5" }).closest("section");
  expect(within(findings!).getAllByRole("row").map((row) => row.lastElementChild?.textContent)).toEqual([
    "Status",
    "Fixed",
    "To fix",
    "Fixed",
    "Left",
    "Left",
  ]);
});

it("should show a cancelled task off the phases", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "2 cancelled" }));

  await user.click(within(screen.getByRole("dialog")).getAllByRole("button", { name: "History" })[0]!);

  expect(await screen.findByText("Cancelled", { selector: ".phasebar-note" })).toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Phases" })).not.toBeInTheDocument();
});

it("should switch between the task and its logs", async () => {
  const user = await renderApp();
  await openTask(user, "Set a due date on a todo and see what is overdue.");
  const views: [string, boolean, boolean][] = [];
  const shown = () =>
    views.push([
      screen.queryByRole("tablist", { name: "Views" })?.querySelector('[aria-selected="true"]')?.textContent ?? "no tab",
      screen.queryByRole("tablist", { name: "Plan files" }) !== null,
      screen.queryByRole("tabpanel", { name: "Logs" }) !== null,
    ]);

  shown();
  await clickTab(user, "Logs");
  shown();
  await clickTab(user, "Task");
  shown();

  expect(views).toEqual([
    ["Task", true, false],
    ["Logs", false, true],
    ["Task", true, false],
  ]);
});

it("should show the task loading", () => {
  renderInApp(<TaskScreen slug="add-due-dates" project={{ name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: null }} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
});

it("should fail to show a task the factory cannot read", async () => {
  theFake().refuse("task", new Refusal("task 'add-due-dates' has a broken task.toml"));

  renderInApp(<TaskScreen slug="add-due-dates" project={{ name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: null }} />);

  expect(await screen.findByText("task 'add-due-dates' has a broken task.toml")).toBeInTheDocument();
});

it("should go back to the board", async () => {
  const { asked, getByRole } = renderInApp(<TaskScreen slug="add-due-dates" project={{ name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: null }} />);

  getByRole("button", { name: "Board" }).click();

  expect(asked.routes).toEqual([{ name: "board" }]);
});

/** Clicks the tab named `name`, if there is one. */
async function clickTab(user: UserEvent, name: string) {
  const tab = screen.queryByRole("tab", { name });
  if (tab) {
    await user.click(tab);
  }
}

function phases(): [string, string][] {
  return within(screen.getByRole("list", { name: "Phases" }))
    .getAllByRole("listitem")
    .map((phase) => [phase.textContent ?? "", phase.className.split(" ")[0] ?? ""]);
}
