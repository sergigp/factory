import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type SchedulerStatus, type Task } from "../api/factory";
import { TEST_NOW, boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask, aSession } from "../test-support/fake-task-builder";
import { titled } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { RunningSection } from "./RunningSection";

const SCHEDULER: SchedulerStatus = { max_agents: 3, running: [{ project: "todo-cli", task: "export-list-as-json", log: undefined }, { project: "todo-cli", task: "search-todos", log: undefined }], queue: [], usage_limit_resets_at: undefined };

it("should show a running task's progress, time and title", async () => {
  seedRunning();
  const task = await runningTask({ plan_progress: { done: 5, total: 10 } });
  renderInApp(<RunningSection tasks={[task]} scheduler={SCHEDULER} />);

  const card = screen.getByRole("article");
  expect(within(card).getByText("Building")).toBeInTheDocument();
  const bar = within(card).getByRole("progressbar", { name: "Plan progress" });
  expect([bar.getAttribute("aria-valuenow"), bar.getAttribute("aria-valuemax")]).toEqual(["5", "10"]);
  expect(within(card).getByText("5/10 tasks")).toBeInTheDocument();
  expect(within(card).queryByText(/plan task/)).toBeNull();
  expect(within(card).getByText("agent running")).toBeInTheDocument();
  expect(within(card).getByText("21 m")).toBeInTheDocument();
  expect(within(card).getByRole("button", { name: titled(JSON_FLAG) })).toBeInTheDocument();
});

it("should show an empty bar before the first plan task is done", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask({ plan_progress: { done: 0, total: 4 } })]} scheduler={SCHEDULER} />);

  expect(screen.getByRole("progressbar", { name: "Plan progress" })).toHaveAttribute("aria-valuenow", "0");
  expect(screen.getByText("0/4 tasks")).toBeInTheDocument();
});

it("should show the round of a task without plan progress", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask({ phase: "planning", plan_progress: undefined, failed_gates: 0 })]} scheduler={SCHEDULER} />);

  expect(screen.getByText("round 1")).toBeInTheDocument();
  expect(screen.queryByRole("progressbar")).toBeNull();
});

it("should show the round of a building task without plan progress", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask({ plan_progress: undefined, failed_gates: 2 })]} scheduler={SCHEDULER} />);

  expect(screen.getByText("round 3")).toBeInTheDocument();
  expect(screen.queryByRole("progressbar")).toBeNull();
});

it("should say how many agent slots are busy", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={SCHEDULER} />);

  expect(screen.getByRole("region", { name: "Running" })).toHaveTextContent("2 of 3 agent slots busy");
});

it("should say the slots are busy while the scheduler is not known", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={undefined} />);

  expect(screen.getByRole("region", { name: "Running" }).querySelector(".hint")?.textContent).toEqual("agent slots busy");
});

it("should show the last tool calls and messages of a running agent", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={SCHEDULER} />);

  await waitFor(() => expect(liveTail().slice(0, 1)).toEqual(["Building: reading the plan."]));
  expect(liveTail().slice(0, 2)).toEqual(["Building: reading the plan.", "Read openspec/changes/export-list-as-json/tasks.md"]);
});

it("should show no live tail if the log cannot be followed", async () => {
  seedRunning();
  theFake().refuse("followLog", new Refusal("the connection dropped"));
  const { asked } = renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={SCHEDULER} />);

  await new Promise((done) => setTimeout(done, 300));

  expect([screen.queryByRole("list", { name: "Live tail" }), asked.notices, asked.refusals]).toEqual([null, [], []]);
});

it("should stop following the log once the agent stops", async () => {
  seedRunning();
  const task = await runningTask();
  const log = task.current_log ?? "";
  const { rerender } = renderInApp(<RunningSection tasks={[task]} scheduler={SCHEDULER} />);
  await waitFor(() => expect(theFake().following("todo-cli", task.slug, log)).toEqual(1));

  rerender(<RunningSection tasks={[]} scheduler={SCHEDULER} />);

  expect([screen.queryByRole("list", { name: "Live tail" }), theFake().following("todo-cli", task.slug, log)]).toEqual([null, 0]);
});

it("should follow the new log when the current log changes", async () => {
  seedRunning();
  const task = await runningTask();
  const old = task.current_log ?? "";
  const { rerender } = renderInApp(<RunningSection tasks={[task]} scheduler={SCHEDULER} />);
  await waitFor(() => expect(liveTail()[0]).toEqual("Building: reading the plan."));

  rerender(<RunningSection tasks={[{ ...task, current_log: PLANNING_LOG }]} scheduler={SCHEDULER} />);

  await waitFor(() => expect(liveTail()[0]).toEqual("Planning: reading the plan."));
  expect(theFake().following("todo-cli", task.slug, old)).toEqual(0);
});

it("should open the full log", async () => {
  seedRunning();
  const task = await runningTask();
  const { asked } = renderInApp(<RunningSection tasks={[task]} scheduler={SCHEDULER} />);

  await userEvent.click(screen.getByRole("button", { name: "Full log" }));

  expect(asked.dialogs).toEqual([{ name: "log", slug: task.slug, log: task.current_log }]);
  expect(asked.routes).toEqual([]);
});

it("should open the task from anywhere on its card", async () => {
  seedRunning();
  const { asked } = renderInApp(<RunningSection tasks={[await runningTask({ plan_progress: { done: 5, total: 10 } })]} scheduler={SCHEDULER} />);

  await userEvent.click(screen.getByText("5/10 tasks"));
  await userEvent.click(await screen.findByText("Building: reading the plan."));
  await userEvent.click(screen.getByRole("button", { name: titled(JSON_FLAG) }));

  const route = { name: "task", slug: "export-list-as-json" };
  expect(asked.routes).toEqual([route, route, route]);
});

it("should open the task from its card while the title is being named", async () => {
  seedRunning();
  const { asked } = renderInApp(<RunningSection tasks={[await runningTask({ title_pending: true, title: undefined })]} scheduler={SCHEDULER} />);

  await userEvent.click(screen.getByText("Naming the task…"));

  expect(asked.routes).toEqual([{ name: "task", slug: "export-list-as-json" }]);
});

it("should not show an open task link", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={SCHEDULER} />);

  expect(within(screen.getByRole("article")).queryByRole("button", { name: "Open task" })).toBeNull();
});

it("should skip opening the task if the click ends a text selection", async () => {
  seedRunning();
  const { asked } = renderInApp(<RunningSection tasks={[await runningTask()]} scheduler={SCHEDULER} />);
  const line = await screen.findByText("Building: reading the plan.");

  await userEvent.pointer([{ keys: "[MouseLeft>]", target: line, offset: 0 }, { offset: 8 }, { keys: "[/MouseLeft]" }]);

  expect([window.getSelection()?.toString(), asked.routes]).toEqual(["Building", []]);
});

it("should skip opening the task from an opened image", async () => {
  seedRunning();
  const { asked } = renderInApp(<RunningSection tasks={[await runningTask({ attachment_names: ["shot.png"] })]} scheduler={SCHEDULER} />);

  await userEvent.click(screen.getByRole("button", { name: "Open shot.png" }));
  const dialog = screen.getByRole("dialog", { name: "shot.png" });
  await userEvent.click(within(dialog).getByRole("img", { name: "shot.png" }));

  expect(dialog).toBeInTheDocument();
  expect(asked.routes).toEqual([]);
});

it("should show nothing while no agent runs", () => {
  seedRunning();
  const { container } = renderInApp(<RunningSection tasks={[]} scheduler={SCHEDULER} />);

  expect(container).toBeEmptyDOMElement();
});

it("should show the cost beside the agent's time", async () => {
  seedRunning();
  renderInApp(<RunningSection tasks={[await runningTask({ cost_usd: 9.4 })]} scheduler={SCHEDULER} />);

  expect(within(screen.getByRole("article")).getByText("21 m · $9.40")).toBeInTheDocument();
});

it("should show only the time if the cost is not known", async () => {
  seedRunning();
  const started = new Date(TEST_NOW.getTime() - 5 * 60_000 - 5_000).toISOString();
  renderInApp(<RunningSection tasks={[await runningTask({ cost_usd: undefined, agent_started_at: started })]} scheduler={SCHEDULER} />);

  const card = within(screen.getByRole("article"));
  expect(card.getByText("5 m")).toBeInTheDocument();
  expect(card.queryByText(/\$/)).toBeNull();
});

const JSON_FLAG = "A --json flag on the list command, for scripts.";
const PLANNING_LOG = "logs/20261201T103200-planning.jsonl";
const BUILDING_LOG = "logs/20261201T114600-building.jsonl";

/** The test's board: `export-list-as-json` building, its agent at work on `BUILDING_LOG` after a planning session on `PLANNING_LOG`. */
function seedRunning(): void {
  const atWork = { ended: undefined, seconds: undefined, outcome: undefined };
  startNewFake({
    projects: [
      aFakeProject([
        aFakeTask(
          { slug: "export-list-as-json", description: JSON_FLAG, phase: "building", agent_running: true },
          { sessions: [aSession({ phase: "planning", log: PLANNING_LOG, ...atWork }), aSession({ phase: "building", log: BUILDING_LOG, ...atWork })] },
        ),
      ]),
    ],
    clock: fakeClock(TEST_NOW),
  });
}

/** The running task as the board reads it, its agent started 21 minutes ago; `overrides` say what differs. */
async function runningTask(overrides: Partial<Task> = {}): Promise<Task> {
  return { ...(await boardTask("export-list-as-json")), agent_started_at: new Date(TEST_NOW.getTime() - 21 * 60_000 - 5_000).toISOString(), ...overrides };
}

const liveTail = () => screen.queryAllByRole("listitem").map((line) => line.textContent ?? "");
