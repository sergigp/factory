import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type Readiness, type Task } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS, boardTask, theClock, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { titled } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { NeedsYouSection } from "./NeedsYouSection";

it("should offer to answer the questions of a task", async () => {
  const { asked } = await renderCards(["config-file-support"]);

  const config = card("Read defaults from a config file in the home directory.");
  expect(within(config).getByText(/^3 questions from the planner · waiting \d+ m$/)).toBeInTheDocument();
  await userEvent.click(within(config).getByRole("button", { name: "Answer 3 questions" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "config-file-support" }]);
  expect(screen.getByRole("region", { name: "Needs you" })).toHaveTextContent("nothing moves until you act");
});

it("should offer to decide the findings of a task", async () => {
  const { asked } = await renderCards(["priority-levels"]);

  await userEvent.click(screen.getByRole("button", { name: "Decide 2 findings" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "priority-levels" }]);
});

it("should offer to decide a plan gap", async () => {
  theFake().setTask("todo-cli", "config-file-support", { open_questions: 0, plan_gap: { from: "building", reason: "the plan lacks a migration" } });
  const { asked } = await renderCards(["config-file-support"]);

  expect(screen.getByText(/^Sent back from Building: the plan must change · waiting/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Decide" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "config-file-support" }]);
});

it("should build a task ready to build", async () => {
  const { asked } = await renderCards(["add-due-dates"]);

  const review = screen.getByRole("button", { name: "Review plan" });
  expect(review).toHaveClass("link");
  expect(primaryButtons()).toEqual(["Build"]);
  await userEvent.click(review);
  await userEvent.click(screen.getByRole("button", { name: "Build" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "add-due-dates" }]);
  await waitFor(async () => expect((await boardTask("add-due-dates")).phase).toEqual("building"));
});

it("should approve a pull request waiting for approval", async () => {
  const { asked } = await renderCards(["todo-templates"]);

  expect(screen.getByText(/^Pull request #42 waits for your approval · waiting/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));

  await waitFor(() => expect(theFake().calls()).toEqual([{ verb: "approve", args: ["todo-cli", "todo-templates"] }]));
  expect(asked.refusals).toEqual([]);
});

it("should disable approve once sent and say when it merges", async () => {
  const { asked } = await renderCards(["todo-templates"]);

  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));

  expect(await screen.findByRole("button", { name: "Approved, merging soon" })).toBeDisabled();
  expect(asked.notices).toEqual(["Approved. The factory merges it at its next check of the pull request, within a minute."]);
});

it("should let approve be clicked again after a refusal", async () => {
  theFake().refuse("approve", new Refusal("the pull request is not ready to merge"));
  await renderCards(["todo-templates"]);

  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));

  expect(await screen.findByRole("button", { name: "Approve and merge" })).toBeEnabled();
});

it("should let approve be clicked again once the task changed", async () => {
  const task = await boardTask("todo-templates");
  const { rerender } = renderInApp(<NeedsYouSection tasks={[task]} readiness={READY} elsewhere={[]} onProject={() => undefined} />);
  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));
  await screen.findByRole("button", { name: "Approved, merging soon" });

  rerender(<NeedsYouSection tasks={[{ ...task, updated_at: theClock().now().toISOString() }]} readiness={READY} elsewhere={[]} onProject={() => undefined} />);

  expect(screen.getByRole("button", { name: "Approve and merge" })).toBeEnabled();
});

it("should offer to open the pull request of a review waiting for approval", async () => {
  const window = fakeDesktopWindow();
  await renderCards(["todo-templates"]);

  const open = screen.getByRole("link", { name: "Open PR ↗" });
  expect(open).not.toHaveTextContent("#42");
  expect(primaryButtons()).toEqual(["Approve and merge"]);
  await userEvent.click(open);

  await waitFor(() => expect(window.opened).toEqual(["https://github.com/sample/todo-cli/pull/42"]));
});

it("should show a stuck agent with retry as the main move", async () => {
  const { asked } = await renderCards(["shell-completions"]);

  const failed = card("Generate shell completions for bash, zsh and fish.");
  expect(failed).toHaveClass("failure");
  expect(within(failed).getByText(/^Agent stuck: 3 failed builds \(lint\) · gave up \d+ m ago$/)).toBeInTheDocument();
  expect(primaryButtons()).toEqual(["Retry"]);
  const see = within(failed).getByRole("button", { name: "See what failed" });
  expect(see).toHaveClass("link");
  await userEvent.click(see);

  expect(asked.routes).toEqual([{ name: "task", slug: "shell-completions" }]);
});

it("should resume a failed run with nothing answered on retry", async () => {
  const { asked } = await renderCards(["import-from-csv"]);

  await userEvent.click(screen.getByRole("button", { name: "Retry" }));

  await waitFor(async () => expect((await boardTask("import-from-csv")).blocked).toBeNull());
  expect(asked.refusals).toEqual([]);
});

it("should start the agent of an idle task", async () => {
  await renderCards(["undo-last-command"]);
  theFake().setTask("todo-cli", "undo-last-command", { agent_running: false });

  await userEvent.click(screen.getByRole("button", { name: "Start agent" }));

  await waitFor(async () => expect((await boardTask("undo-last-command")).agent_running).toEqual(true));
});

it("should offer no move on a task whose project is not ready", async () => {
  await renderCards(["undo-last-command"], WITHOUT_PLAYBOOKS);

  const idle = card("Undo the last command, as long as nothing else changed the todo file since");
  expect(within(idle).getAllByRole("button").map((button) => button.textContent)).toEqual([
    expect.stringMatching(/^#\d+ Undo the last command, as long as nothing else changed the todo file since$/),
  ]);
  expect(within(idle).getByText(/^No agent starts until the project is ready · waiting/)).toBeInTheDocument();
});

it("should show a refused move in the refusal banner", async () => {
  theFake().refuse("approve", new Refusal("the pull request is not ready to merge"));
  const { asked } = await renderCards(["todo-templates"]);

  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));

  await waitFor(() => expect(asked.refusals.map((refusal) => refusal.detail ?? refusal.title)).toEqual(["the pull request is not ready to merge"]));
});

it("should warn on a task waiting longer than usual", async () => {
  const fresh = await boardTask("config-file-support");
  const stale = { ...fresh, updated_at: new Date(theClock().now().getTime() - 6 * 3_600_000).toISOString() };
  renderInApp(<NeedsYouSection tasks={[stale]} readiness={READY} elsewhere={[]} onProject={() => undefined} />);

  expect(card("Read defaults from a config file in the home directory.")).toHaveClass("long-wait");
  expect(screen.getByText("Waiting longer than usual")).toBeInTheDocument();
});

it("should announce other projects' waiting tasks and switch to them", async () => {
  const chosen: string[] = [];
  await renderCards(["config-file-support"], READY, [{ name: "yarrtube", waiting: 2 }], (name) => chosen.push(name));

  await userEvent.click(screen.getByRole("button", { name: "2 waiting in yarrtube" }));

  expect(chosen).toEqual(["yarrtube"]);
});

it("should show only other projects' waiting tasks if nothing here needs you", async () => {
  await renderCards([], READY, [{ name: "yarrtube", waiting: 1 }]);

  expect([screen.queryByRole("heading", { name: "Needs you" }), screen.getByRole("button", { name: "1 waiting in yarrtube" }), screen.queryAllByRole("article")]).toEqual([
    null,
    expect.anything(),
    [],
  ]);
});

it("should show nothing if nothing waits here or elsewhere", async () => {
  const { container } = await renderCards([]);

  expect(container).toBeEmptyDOMElement();
});

async function renderCards(slugs: string[], readiness: Readiness = READY, elsewhere: { name: string; waiting: number }[] = [], onProject: (name: string) => void = () => undefined) {
  const tasks: Task[] = await Promise.all(slugs.map((slug) => boardTask(slug)));
  return renderInApp(<NeedsYouSection tasks={tasks} readiness={readiness} elsewhere={elsewhere} onProject={onProject} />);
}

const card = (title: string) => screen.getByText(titled(title)).closest("article") as HTMLElement;
const primaryButtons = () => screen.getAllByRole("button").filter((button) => button.classList.contains("primary")).map((button) => button.textContent);
