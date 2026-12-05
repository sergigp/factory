import { screen, within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type ProjectBoard } from "../api/factory";
import { READY, boardTask, theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { TaskScreen } from "./TaskScreen";

it("should show the task and where it stands", async () => {
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");

  expect(screen.getByTitle("Set a due date on a todo and see what is overdue.")).toBeInTheDocument();
  expect(screen.getByText("2 of 4 waiting on you")).toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Phases" })).not.toBeInTheDocument();
});

it("should not say where the task stands in the top bar", async () => {
  const user = await renderApp();
  await openTask(user, "Set a due date on a todo and see what is overdue.");
  const waiting = screen.getByRole("banner").textContent;
  await user.click(screen.getByRole("button", { name: "Board" }));
  await openTask(user, "A --json flag on the list command, for scripts.");
  const building = screen.getByRole("banner").textContent;

  expect([waiting, building].map((text) => /Agent is building|Waiting on you|Waiting for an agent/.test(text ?? ""))).toEqual([false, false]);
});

it("should head the task with its title and keep the description as tooltip", async () => {
  theFake().setTitle("todo-cli", "add-due-dates", "Due dates and overdue filter");
  const user = await renderApp();

  await openTask(user, "Due dates and overdue filter");

  expect([
    screen.getByTitle("Set a due date on a todo and see what is overdue.").textContent,
    screen.getByText("Set a due date on a todo and see what is overdue.", { selector: "p" }),
  ]).toEqual(["Due dates and overdue filter", expect.anything()]);
});

it("should walk through what waits on you", async () => {
  const user = await renderApp();
  await openTask(user, "Read defaults from a config file in the home directory.");
  const steps = [screen.getByText(/waiting on you$/).textContent];
  const next = async () => {
    await user.click(screen.getByRole("button", { name: "Next waiting" }));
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
  await user.click(screen.getByRole("button", { name: "Next waiting" }));

  expect(await screen.findByTitle("Read defaults from a config file in the home directory.")).toBeInTheDocument();
});

it("should hide Next waiting if no other task waits", async () => {
  const onlyThis = { ...emptyProject(), tasks: [await boardTask("add-due-dates")] };
  const only = renderInApp(<TaskScreen slug="add-due-dates" project={onlyThis} />);
  await screen.findByRole("heading", { name: "History" });
  const shown = [screen.getByRole("banner").textContent?.includes("1 of 1 waiting on you"), screen.queryByRole("button", { name: /^Next/ })];
  only.unmount();

  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);
  await screen.findByRole("heading", { name: "History" });

  expect([...shown, screen.queryByRole("button", { name: /^Next/ })]).toEqual([true, null, null]);
});

it("should show where a task stands while an agent works on it", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");

  const box = screen.getByRole("heading", { level: 2, name: "Agent is building" }).closest("section");
  expect(box).toHaveTextContent("Agent is buildingThis page updates when the agent is done.");
  const questions = screen.getByRole("heading", { name: "Questions · 1" }).closest("section");
  expect(questions).toHaveTextContent("Q1Which date formats should --due accept?ISO dates only (2026-12-24).");
  expect(screen.getByRole("tablist", { name: "Plan files" })).toBeInTheDocument();
});

it("should not head the overview with the status line", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, "Set a due date on a todo and see what is overdue.");

  expect(screen.queryAllByRole("heading", { level: 1 }).map((heading) => heading.textContent)).toEqual([]);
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

it("should show the change below the questions", async () => {
  const user = await renderApp();

  await openTask(user, "Read defaults from a config file in the home directory.");

  expect(changeBelow("The agent has 3 questions")).toEqual(["proposal.md", "design.md", "tasks.md · 0/2", "specs/config-file-support/spec.md"]);
});

it("should show the change below the findings", async () => {
  const user = await renderApp();

  await openTask(user, "Give each todo a priority and sort by it.");

  expect(changeBelow("2 findings need your decision")).toEqual(["proposal.md", "design.md", "tasks.md · 3/4", "specs/priority-levels/spec.md"]);
});

it("should show the change below the checks", async () => {
  const user = await renderApp();

  await openTask(user, "Generate shell completions for bash, zsh and fish.");

  expect(changeBelow("Building stopped: building failed its checks 3 times")).toEqual([
    "proposal.md",
    "design.md",
    "tasks.md · 2/3",
    "specs/shell-completions/spec.md",
  ]);
});

it("should say a backlog task has no plan files yet", async () => {
  const user = await renderApp();

  await openTask(user, "Move finished todos out of the main list into an archive file.");

  const change = screen.queryByRole("region", { name: "Change" });
  expect([change?.textContent, screen.getAllByText("This task has no plan files yet.").length]).toEqual([
    "ChangeThis task has no plan files yet.",
    1,
  ]);
});

it("should keep the file chosen when the task's need changes", async () => {
  const user = await renderApp();
  await openTask(user, "Give each todo a priority and sort by it.");
  await user.click(screen.getByRole("tab", { name: "design.md" }));

  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "leave" }, comment: "" });

  await screen.findByRole("heading", { level: 2, name: "Agent is verifying" });
  const change = screen.getByRole("region", { name: "Change" });
  expect(within(change).getByRole("tab", { selected: true }).textContent).toEqual("design.md");
});

it("should show a plan gap as the question to decide", async () => {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
  const user = await renderApp();

  await openTask(user, "Give each todo a priority and sort by it.");

  expect([
    screen.queryByRole("heading", { level: 1 })?.textContent,
    screen.queryByRole("heading", { name: "To decide" })?.closest("section")?.textContent,
    screen.queryByText(CODE_KEPT) !== null,
    screen.queryByRole("button", { name: "Run the checks now" }),
  ]).toEqual([
    "Sent back from Verification: the plan must change",
    "To decidethe plan must answer: The flag is --priority, the plan says --prio",
    true,
    null,
  ]);
});

it("should switch between the task and its logs", async () => {
  const user = await renderApp();
  await openTask(user, "Set a due date on a todo and see what is overdue.");
  const views: [string, boolean, boolean][] = [];
  const shown = () =>
    views.push([
      screen.queryByRole("tablist", { name: "Task views" })?.querySelector('[aria-selected="true"]')?.textContent ?? "no tab",
      screen.queryByRole("tablist", { name: "Plan files" }) !== null,
      screen.queryByRole("tabpanel", { name: "Logs" }) !== null,
    ]);

  shown();
  await clickTab(user, "Logs");
  shown();
  await clickTab(user, "Overview");
  shown();

  expect(views).toEqual([
    ["Overview", true, false],
    ["Logs", false, true],
    ["Overview", true, false],
  ]);
});

it("should show the task loading", () => {
  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
});

it("should fail to show a task the factory cannot read", async () => {
  theFake().refuse("task", new Refusal("task 'add-due-dates' has a broken task.toml"));

  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  expect(await screen.findByText("task 'add-due-dates' has a broken task.toml")).toBeInTheDocument();
});

it("should go back to the board", async () => {
  const { asked, getByRole } = renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  getByRole("button", { name: "Board" }).click();

  expect(asked.routes).toEqual([{ name: "board" }]);
});

const CODE_KEPT = "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.";

/** Clicks the tab named `name`, if there is one. */
async function clickTab(user: UserEvent, name: string) {
  const tab = screen.queryByRole("tab", { name });
  if (tab) {
    await user.click(tab);
  }
}

/** The tabs of the "Change" section, if it comes after the panel headed
 * `panel`; else what is wrong. */
function changeBelow(panel: string): string[] | string {
  const heading = screen.getByRole("heading", { level: 1, name: panel });
  const change = screen.queryByRole("region", { name: "Change" });
  if (change === null) {
    return "no Change section";
  }
  if (!(heading.compareDocumentPosition(change) & Node.DOCUMENT_POSITION_FOLLOWING)) {
    return "the Change section is above the panel";
  }
  return within(change)
    .getAllByRole("tab")
    .map((tab) => tab.textContent ?? "");
}

function emptyProject(): ProjectBoard {
  return { name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: null };
}
