import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { boardProject, theClock } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { DoneTodaySection } from "./DoneTodaySection";

it("should show the tasks closed or cancelled today and how they ended", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, theClock().now()).doneToday} />);

  const rows = screen.getAllByRole("listitem");
  expect(rows.map((row) => [within(row).getByText(/^(Closed|Cancelled)$/).textContent, within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, "")])).toEqual([
    ["Closed", "Pin a todo to the top of the list."],
    ["Cancelled", "Remind me of what is due."],
  ]);
  expect(within(rows[0]!).getByText(/^✓ Merged at \d\d:\d\d$/)).toBeInTheDocument();
});

it("should show only when it closed if the pull request closed without a merge", async () => {
  const project = await boardProject("todo-cli");
  const tasks = boardSections(project.tasks, "todo-cli", null, theClock().now()).doneToday.map((task) =>
    task.slug === "pin-todos" ? { ...task, pull_request_status: { state: "closed" as const, review: "none" as const, up_to_date: true, checks: [] } } : task,
  );
  renderInApp(<DoneTodaySection tasks={tasks} />);

  const row = screen.getAllByRole("listitem")[0]!;

  expect(within(row).getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", "https://github.com/sample/todo-cli/pull/41");
  expect(within(row).getByText(/^Closed at \d\d:\d\d$/)).toBeInTheDocument();
  expect(within(row).queryByText(/Merged|Cancelled|✓|✕/)).toBeNull();
});

it("should show when it merged and the pull request button for a merged task", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, theClock().now()).doneToday} />);

  const row = within(screen.getAllByRole("listitem")[0]!);

  expect(row.getByText("Closed")).toBeInTheDocument();
  expect(row.getByText(/^✓ Merged at \d\d:\d\d$/)).toBeInTheDocument();
  expect(row.getByRole("link", { name: "PR ↗" }).querySelector("svg")).not.toBeNull();
  expect(row.queryByText("Merged")).toBeNull();
});

it("should show cancelled and the cancelled badge for a cancelled task", async () => {
  const project = await boardProject("todo-cli");
  renderInApp(<DoneTodaySection tasks={boardSections(project.tasks, "todo-cli", null, theClock().now()).doneToday} />);

  const row = within(screen.getAllByRole("listitem")[1]!);

  expect(row.getByText("Cancelled")).toBeInTheDocument();
  expect(row.getByText(/^✕ Cancelled at \d\d:\d\d$/)).toBeInTheDocument();
  expect(row.queryByRole("link")).toBeNull();
});

it("should show a thumbnail of each image next to the title, opening it at full size", async () => {
  const user = userEvent.setup();
  const project = await boardProject("todo-cli");
  const tasks = boardSections(project.tasks, "todo-cli", null, theClock().now()).doneToday.map((task) =>
    task.slug === "pin-todos" ? { ...task, slug: "share-a-list", attachment_names: ["01-sketch.png", "02-flow.png"] } : task,
  );
  renderInApp(<DoneTodaySection tasks={tasks} />);

  const images = within(screen.getByRole("group", { name: "Images" }));
  await user.click(images.getByRole("button", { name: "Open 01-sketch.png" }));

  expect([images.getAllByRole("button").map((button) => button.getAttribute("aria-label")), screen.getByRole("dialog", { name: "01-sketch.png" }) !== null]).toEqual([
    ["Open 01-sketch.png", "Open 02-flow.png"],
    true,
  ]);
});

it("should leave out tasks closed before today", async () => {
  const project = await boardProject("todo-cli");
  const sections = boardSections(project.tasks, "todo-cli", null, theClock().now());

  expect(sections.doneToday.map((task) => task.slug).sort()).toEqual(["pin-todos", "todo-reminders"]);
  expect(project.tasks.filter((task) => task.phase === "closed" || task.phase === "cancelled")).toHaveLength(2);
});
