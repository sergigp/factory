import { screen, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { boardProject } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { DoneTodaySection } from "./DoneTodaySection";

it("should show the tasks closed or cancelled today and how they ended", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, new Date()).doneToday} />);

  const rows = screen.getAllByRole("listitem");
  expect(rows.map((row) => [within(row).getByText(/^(Closed|Cancelled)$/).textContent, within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, "")])).toEqual([
    ["Closed", "Pin a todo to the top of the list."],
    ["Cancelled", "Remind me of what is due."],
  ]);
  expect(screen.getByRole("region", { name: "Done today" })).toHaveTextContent("older tasks are in the archive");
  expect(within(rows[0]!).getByText(/^\d\d:\d\d$/)).toBeInTheDocument();
});

it("should link the pull request of a closed task", async () => {
  const project = await boardProject("todo-cli");
  const tasks = boardSections(project.tasks, "todo-cli", null, new Date()).doneToday.map((task) =>
    task.slug === "pin-todos" ? { ...task, pull_request_status: { state: "closed" as const, review: "none" as const, up_to_date: true, checks: [] } } : task,
  );
  renderInApp(<DoneTodaySection tasks={tasks} />);

  const row = screen.getAllByRole("listitem")[0]!;

  expect(within(row).getByRole("link", { name: "PR #41 ↗" })).toHaveAttribute("href", "https://github.com/sample/todo-cli/pull/41");
  expect(within(row).queryByText("Merged")).toBeNull();
  expect(row).not.toHaveTextContent("✓ closed");
});

it("should label a merged task and link its pull request", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, new Date()).doneToday} />);

  const row = within(screen.getAllByRole("listitem")[0]!);

  expect([row.getByText("Closed"), row.getByText("Merged"), row.getByText(/^\d\d:\d\d$/)]).toHaveLength(3);
  expect(row.getByRole("link", { name: "PR #41 ↗" }).querySelector("svg")).not.toBeNull();
});

it("should show only the badge for a cancelled task", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, new Date()).doneToday} />);

  const row = screen.getAllByRole("listitem")[1]!;

  expect(within(row).queryByText("Merged")).toBeNull();
  expect(row).not.toHaveTextContent("✕ cancelled");
  expect(within(row).queryByRole("link")).toBeNull();
});

it("should leave out tasks closed before today", async () => {
  const project = await boardProject("todo-cli");
  const sections = boardSections(project.tasks, "todo-cli", null, new Date());

  expect(sections.doneToday.map((task) => task.slug).sort()).toEqual(["pin-todos", "todo-reminders"]);
  expect(project.tasks.filter((task) => task.phase === "closed" || task.phase === "cancelled")).toHaveLength(2);
});
