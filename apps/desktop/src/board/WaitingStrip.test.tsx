import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type SchedulerStatus } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS, boardProject, boardTask, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { renderInApp } from "../test-support/render-in-app";
import { WaitingStrip } from "./WaitingStrip";

/** The scheduler of the sample board: one task queued for an agent. */
const UNDO_QUEUED: SchedulerStatus = {
  max_agents: 2, running: [{ project: "todo-cli", task: "export-list-as-json", log: null }],
  queue: [{ project: "todo-cli", task: "undo-last-command", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null }],
  usage_limit_resets_at: null,
};

it("should list what waits on you, each with its next move", async () => {
  const todo = await boardProject("todo-cli");
  renderInApp(<WaitingStrip project="todo-cli" scheduler={UNDO_QUEUED} readiness={READY} tasks={todo.tasks} elsewhere={[]} onProject={() => undefined} />);

  expect(screen.getByRole("heading", { name: "Waiting on you · 5" })).toBeInTheDocument();
  expect(cards()).toEqual([
    "Read defaults from a config file in the home directory. | The planner has 3 questions for you. | Answer 3 questions",
    "Set a due date on a todo and see what is overdue. | The plan is written and needs your approval before anything is built. | Review plan",
    "Generate shell completions for bash, zsh and fish. | Stopped in Building: building failed its checks 3 times. | Failed check: lint. | See what failed | Open worktree",
    "Import todos from a CSV file. | Stopped in Building: building stopped after 3 failed runs. | See what failed | Open worktree",
    "Give each todo a priority and sort by it. | Verification found 2 things that need your decision. | Decide",
  ]);
});

it("should ask to review a pull request that waits for approval", async () => {
  const approving = { ...(await boardTask("sort-by-created-date")), waits_on: "human" as const, waiting_for: "approval" as const };
  const { asked } = renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[approving]} elsewhere={[]} onProject={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "Review pull request" }));

  expect([cards(), asked.routes]).toEqual([
    ["A --sort created option on the list command. | The pull request is green and needs a person's approval before it merges. | Review pull request"],
    [{ name: "task", slug: "sort-by-created-date" }],
  ]);
});

it("should show the title of a waiting task", async () => {
  const waiting = { ...(await boardTask("add-due-dates")), title: "Due dates and overdue filter" };
  renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[waiting]} elsewhere={[]} onProject={() => undefined} />);

  expect(screen.getAllByRole("button").map((button) => button.textContent)).toEqual(["Due dates and overdue filter", "Review plan"]);
});

it("should head a waiting card without trailing punctuation, the description as tooltip", async () => {
  const description = "Set a due date on a todo, and:";
  const waiting = { ...(await boardTask("add-due-dates")), title: null, description };
  renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[waiting]} elsewhere={[]} onProject={() => undefined} />);

  const title = screen.getAllByRole("button")[0];
  expect([title.textContent, title.title]).toEqual(["Set a due date on a todo, and", description]);
});

it("should open the task of a card's next move", async () => {
  const todo = await boardProject("todo-cli");
  const { asked } = renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={todo.tasks} elsewhere={[]} onProject={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "Answer 3 questions" }));
  await userEvent.click(screen.getByRole("button", { name: "Review plan" }));
  await userEvent.click(screen.getAllByRole("button", { name: "See what failed" })[0]!);
  await userEvent.click(screen.getByRole("button", { name: "Decide" }));
  await userEvent.click(screen.getByRole("button", { name: "Give each todo a priority and sort by it." }));

  expect(asked.routes).toEqual(
    ["config-file-support", "add-due-dates", "shell-completions", "priority-levels", "priority-levels"].map((slug) => ({
      name: "task",
      slug,
    })),
  );
});

it("should say where a plan gap sent the task back from and offer to decide", async () => {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
  const sentBack = await boardTask("priority-levels");
  const { asked } = renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[sentBack]} elsewhere={[]} onProject={() => undefined} />);

  expect(cards()).toEqual(["Give each todo a priority and sort by it. | Sent back from Verification: the plan must change. | Decide"]);
  await userEvent.click(screen.getByRole("button", { name: "Decide" }));
  expect(asked.routes).toEqual([{ name: "task", slug: "priority-levels" }]);
});

it("should open the worktree of a blocked task in VS Code", async () => {
  const window = fakeDesktopWindow();
  const todo = await boardProject("todo-cli");
  const { asked } = renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={todo.tasks} elsewhere={[]} onProject={() => undefined} />);

  await userEvent.click(screen.getAllByRole("button", { name: "Open worktree" })[0]!);

  await waitFor(() => expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/shell-completions"]));
  expect(asked.notices).toEqual([]);
});

it("should say if the system fails to open the worktree", async () => {
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const todo = await boardProject("todo-cli");
  const { asked } = renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={todo.tasks} elsewhere={[]} onProject={() => undefined} />);

  await userEvent.click(screen.getAllByRole("button", { name: "Open worktree" })[0]!);

  await waitFor(() => expect(asked.notices).toEqual(["no application handles vscode: links"]));
});

it("should start the agent of a task no agent runs", async () => {
  const yarrtube = await boardProject("yarrtube");
  renderInApp(<WaitingStrip project="yarrtube" scheduler={null} readiness={READY} tasks={yarrtube.tasks} elsewhere={[]} onProject={() => undefined} />, "yarrtube");

  await userEvent.click(screen.getByRole("button", { name: "Start agent" }));

  await waitFor(async () => expect((await boardTask("retry-failed-downloads", "yarrtube")).agent_running).toEqual(true));
});

it("should offer no Start agent on a waiting card when the project is not ready", async () => {
  const yarrtube = await boardProject("yarrtube");
  renderInApp(<WaitingStrip project="yarrtube" scheduler={null} readiness={WITHOUT_PLAYBOOKS} tasks={yarrtube.tasks} elsewhere={[]} onProject={() => undefined} />, "yarrtube");

  expect(cards()).toEqual([
    "Retry a failed download three times before giving up. | It is ready for planning, and no agent starts until the project is ready.",
  ]);
});

it("should say the last run's problem on an idle waiting card", async () => {
  const yarrtube = await boardProject("yarrtube");
  const tasks = yarrtube.tasks.map((task) => ({ ...task, problem: "task 'retry-failed-downloads' has no worktree to work in" }));
  renderInApp(<WaitingStrip project="yarrtube" scheduler={null} readiness={READY} tasks={tasks} elsewhere={[]} onProject={() => undefined} />, "yarrtube");

  expect(cards()).toEqual([
    "Retry a failed download three times before giving up. | It is ready for planning, and its last run did not go through: task 'retry-failed-downloads' has no worktree to work in. | Start agent",
  ]);
});

it("should fail to start the agent if the factory refuses", async () => {
  theFake().refuse("run", new Refusal("project 'yarrtube' is paused"));
  const yarrtube = await boardProject("yarrtube");
  const { asked } = renderInApp(<WaitingStrip project="yarrtube" scheduler={null} readiness={READY} tasks={yarrtube.tasks} elsewhere={[]} onProject={() => undefined} />, "yarrtube");

  await userEvent.click(screen.getByRole("button", { name: "Start agent" }));

  await waitFor(() => expect(asked.refusals).toEqual([{ title: "The factory refused", detail: "project 'yarrtube' is paused" }]));
});

it("should show no strip if nothing waits anywhere", async () => {
  renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[await boardTask("export-list-as-json")]} elsewhere={[]} onProject={() => undefined} />);

  expect(screen.queryByRole("region", { name: "Waiting on you" })).not.toBeInTheDocument();
});

it("should show only the other projects if nothing waits here", async () => {
  const elsewhere = [await boardProject("yarrtube")];
  renderInApp(<WaitingStrip project="todo-cli" scheduler={null} readiness={READY} tasks={[await boardTask("export-list-as-json")]} elsewhere={elsewhere} onProject={() => undefined} />);

  const strip = screen.getByRole("region", { name: "Waiting on you" });
  expect(within(strip).getAllByRole("button").map((button) => button.textContent)).toEqual(["1 waiting in yarrtube"]);
  expect(screen.queryByRole("heading", { name: "Waiting on you · 0" })).not.toBeInTheDocument();
  expect(screen.queryByText("Nothing here needs you.")).not.toBeInTheDocument();
});

it("should point to the other projects where something waits", async () => {
  const chosen: string[] = [];
  const elsewhere = [await boardProject("todo-cli"), await boardProject("yarrtube")];
  renderInApp(<WaitingStrip project="todo-cli" scheduler={UNDO_QUEUED} readiness={READY} tasks={[]} elsewhere={elsewhere} onProject={(name) => chosen.push(name)} />, "dotfiles");

  await userEvent.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));

  expect(screen.getAllByRole("button").map((button) => button.textContent)).toEqual(["5 waiting in todo-cli", "1 waiting in yarrtube"]);
  expect(chosen).toEqual(["yarrtube"]);
});

function cards(): string[] {
  return screen.queryAllByRole("article").map((card) =>
    [
      within(card).getAllByRole("button")[0]?.textContent,
      ...Array.from(card.querySelectorAll("p")).map((paragraph) => paragraph.textContent),
      ...within(card).getAllByRole("button").slice(1).map((button) => button.textContent),
    ].join(" | "),
  );
}
