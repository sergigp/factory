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
  expect(rows.map((row) => [within(row).getByText(/^(Closed|Cancelled)$/).textContent, within(row).getAllByRole("button")[0]?.textContent, within(row).getByText(/^[✓✕]/).textContent])).toEqual([
    ["Closed", "Pin a todo to the top of the list.", "✓ merged · PR #41"],
    ["Cancelled", "Remind me of what is due.", "✕ cancelled"],
  ]);
  expect(screen.getByRole("region", { name: "Done today" })).toHaveTextContent("closed today");
  expect(within(rows[0]!).getByText(/^\d\d:\d\d$/)).toBeInTheDocument();
});

it("should leave out tasks closed before today", async () => {
  const project = await boardProject("todo-cli");
  const sections = boardSections(project.tasks, "todo-cli", null, new Date());

  expect(sections.doneToday.map((task) => task.slug).sort()).toEqual(["pin-todos", "todo-reminders"]);
  expect(project.tasks.filter((task) => task.phase === "closed" || task.phase === "cancelled")).toHaveLength(7);
});

it("should say closed, not merged, for a pull request that was not merged", async () => {
  const project = await boardProject("todo-cli");
  const tasks = boardSections(project.tasks, "todo-cli", null, new Date()).doneToday.map((task) =>
    task.slug === "pin-todos" ? { ...task, pull_request_status: { state: "closed" as const, review: "none" as const, up_to_date: true, checks: [] } } : task,
  );
  renderInApp(<DoneTodaySection tasks={tasks} />);

  const row = screen.getAllByRole("listitem")[0]!;
  expect(within(row).getByText("✓ closed · PR #41")).not.toHaveClass("merged");
});
