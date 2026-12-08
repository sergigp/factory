import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type SchedulerStatus } from "../api/factory";
import { boardProject, theClock, theFake } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { QueueSection } from "./QueueSection";

type Entry = SchedulerStatus["queue"][number];

it("should number this project's queued tasks by their place in the whole queue", async () => {
  renderInApp(<QueueSection rows={await queueOf(THREE())} />);

  expect(rowsShown().map((row) => [within(row).getByText(/^\d$/).textContent, within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, "")])).toEqual([
    ["1", "Undo the last command, as long as nothing else changed the todo file since"],
    ["3", "Move finished todos out of the main list into an archive file."],
    ["4", "Colour output by priority: high in red, low in grey, when the terminal supports it."],
  ]);
  expect(screen.getByRole("region", { name: "Queue" })).toHaveTextContent("waiting for a free agent slot · drag to change the order");
});

it("should note a paused or failed queued task and its wait", async () => {
  const queue = THREE();
  queue[0] = entry("todo-cli", "undo-last-command", { paused: true });
  queue[3] = entry("todo-cli", "colour-output-by-priority", { problem: "no playbook declared for building" });
  renderInApp(<QueueSection rows={await queueOf(queue)} />);

  const [first, , last] = rowsShown();
  expect(within(first!).getByText("paused")).toBeInTheDocument();
  expect(within(first!).getByText("12 m")).toBeInTheDocument();
  expect(within(last!).getByText("not started: no playbook declared for building")).toBeInTheDocument();
});

it("should move a task by dragging it onto another", async () => {
  const rows = await queueOf(THREE());
  const { rerender } = renderInApp(<QueueSection rows={rows} />);
  const [first, , last] = rowsShown();

  fireEvent.dragStart(last!);
  fireEvent.dragOver(first!);
  fireEvent.drop(first!);

  await waitFor(async () => expect(await fakeOrder()).toEqual(["colour-output-by-priority", "undo-last-command", "retry-failed-downloads", "archive-done-todos"]));
  rerender(<QueueSection rows={await readRows()} />);
  expect(titles().map((title) => title?.slice(0, 12))).toEqual(["Colour outpu", "Undo the las", "Move finishe"]);
});

it("should show a drop line while dragging over a row", async () => {
  renderInApp(<QueueSection rows={await queueOf(THREE())} />);
  const [first, second, third] = rowsShown();

  fireEvent.dragStart(third!);
  fireEvent.dragOver(first!);
  const above = first!.className;
  fireEvent.dragOver(second!);
  const [firstAfter, secondAfter] = [first!.className, second!.className];
  fireEvent.dragEnd(third!);

  expect([above.includes("drop-before"), firstAfter.includes("drop-"), secondAfter.includes("drop-before"), rowsShown().some((row) => row.className.includes("drop-"))]).toEqual([true, false, true, false]);
});

it("should put the drop line after a row below the dragged one", async () => {
  renderInApp(<QueueSection rows={await queueOf(THREE())} />);
  const [first, second] = rowsShown();

  fireEvent.dragStart(first!);
  fireEvent.dragOver(second!);

  expect(second!.className).toContain("drop-after");
});

it("should move a task up and down past another project's task", async () => {
  renderInApp(<QueueSection rows={await queueOf(THREE())} />);

  await userEvent.click(screen.getByRole("button", { name: "Move Move finished todos out of the main list into an archive file. up" }));

  await waitFor(async () => expect(await fakeOrder()).toEqual(["archive-done-todos", "undo-last-command", "retry-failed-downloads", "colour-output-by-priority"]));

  await userEvent.click(screen.getByRole("button", { name: "Move Undo the last command, as long as nothing else changed the todo file since down" }));

  await waitFor(async () => expect(await fakeOrder()).toEqual(["archive-done-todos", "retry-failed-downloads", "undo-last-command", "colour-output-by-priority"]));
});

it("should not move the first task up nor the last down", async () => {
  renderInApp(<QueueSection rows={await queueOf(THREE())} />);
  const [first, , last] = rowsShown();

  expect([
    within(first!).getByRole("button", { name: /up$/ }).hasAttribute("disabled"),
    within(first!).getByRole("button", { name: /down$/ }).hasAttribute("disabled"),
    within(last!).getByRole("button", { name: /up$/ }).hasAttribute("disabled"),
    within(last!).getByRole("button", { name: /down$/ }).hasAttribute("disabled"),
  ]).toEqual([true, false, false, true]);
});

it("should show the refusal and keep the order if a move is refused", async () => {
  const rows = await queueOf(THREE());
  theFake().refuse("moveInQueue", new Refusal("the queue changed"));
  const { asked } = renderInApp(<QueueSection rows={rows} />);

  await userEvent.click(screen.getByRole("button", { name: /Colour output by priority.* up$/ }));

  await waitFor(() => expect(asked.refusals).toHaveLength(1));
  expect(await fakeOrder()).toEqual(["undo-last-command", "retry-failed-downloads", "archive-done-todos", "colour-output-by-priority"]);
});

it("should open the whole queue", async () => {
  const { asked } = renderInApp(<QueueSection rows={await queueOf(THREE())} />);

  await userEvent.click(screen.getByRole("button", { name: "Whole queue" }));

  expect(asked.dialogs).toEqual([{ name: "queue" }]);
});

it("should show nothing while no task is queued", () => {
  const { container } = renderInApp(<QueueSection rows={[]} />);

  expect(container).toBeEmptyDOMElement();
});

it("should show a queued task's cost", async () => {
  const rows = await queueOf(THREE());
  renderInApp(<QueueSection rows={rows.map((row) => ({ ...row, task: { ...row.task, cost_usd: 3.8 } }))} />);

  expect(rowsShown()[0]).toHaveTextContent("$3.80");
});

const entry = (project: string, task: string, extra: Partial<Entry> = {}): Entry => ({ project, task, waiting_since: new Date(theClock().now().getTime() - 12 * 60_000).toISOString(), paused: false, problem: null, ...extra });

/** Three of todo-cli's tasks wait for an agent, with a yarrtube one between the first two and the last. */
async function queueOf(queue: Entry[]) {
  theFake().setTask("todo-cli", "archive-done-todos", { phase: "planning", waits_on: "agent" });
  theFake().setTask("todo-cli", "colour-output-by-priority", { phase: "building", waits_on: "agent" });
  theFake().setScheduler({ max_agents: 2, running: [], queue, usage_limit_resets_at: null });
  return readRows();
}

async function readRows() {
  const project = await boardProject("todo-cli");
  return boardSections(project.tasks, "todo-cli", await theFake().scheduler(), theClock().now()).queue;
}

const THREE = () => [
  entry("todo-cli", "undo-last-command"),
  entry("yarrtube", "retry-failed-downloads"),
  entry("todo-cli", "archive-done-todos"),
  entry("todo-cli", "colour-output-by-priority"),
];

const rowsShown = () =>
  within(screen.getByRole("list", { name: "Queued tasks" }))
    .getAllByRole("listitem");
const titles = () => rowsShown().map((row) => within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, ""));
const fakeOrder = async () => (await theFake().scheduler()).queue.map((each) => each.task);
