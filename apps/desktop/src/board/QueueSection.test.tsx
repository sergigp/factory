import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type SchedulerStatus } from "../api/factory";
import { TEST_NOW, boardProject, startNewFake, theClock, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { QueueSection } from "./QueueSection";

type Entry = SchedulerStatus["queue"][number];

it("should number this project's queued tasks by their place in the whole queue", async () => {
  seedQueue(THREE());
  renderInApp(<QueueSection rows={await readRows()} />);

  expect(rowsShown().map((row) => [within(row).getByText(/^\d$/).textContent, within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, "")])).toEqual([
    ["1", UNDO],
    ["3", ARCHIVE],
    ["4", COLOUR],
  ]);
  expect(screen.getByRole("region", { name: "Queue" })).toHaveTextContent("waiting for a free agent slot · drag to change the order");
});

it("should note a paused or failed queued task and its wait", async () => {
  const queue = THREE();
  queue[0] = entry("todo-cli", "undo-last-command", { paused: true });
  queue[3] = entry("todo-cli", "colour-output-by-priority", { problem: "no playbook declared for building" });
  seedQueue(queue);
  renderInApp(<QueueSection rows={await readRows()} />);

  const [first, , last] = rowsShown();
  expect(within(first!).getByText("paused")).toBeInTheDocument();
  expect(within(first!).getByText("12 m")).toBeInTheDocument();
  expect(within(last!).getByText("not started: no playbook declared for building")).toBeInTheDocument();
});

it("should move a task by dragging it onto another", async () => {
  seedQueue(THREE());
  const rows = await readRows();
  const { rerender } = renderInApp(<QueueSection rows={rows} />);
  const [first, , last] = rowsShown();

  fireEvent.dragStart(last!);
  fireEvent.dragOver(first!);
  fireEvent.drop(first!);

  await waitFor(async () => expect(await fakeOrder()).toEqual(["colour-output-by-priority", "undo-last-command", "retry-failed-downloads", "archive-done-todos"]));
  rerender(<QueueSection rows={await readRows()} />);
  expect(titles()).toEqual([COLOUR, UNDO, ARCHIVE]);
});

it("should show a drop line while dragging over a row", async () => {
  seedQueue(THREE());
  renderInApp(<QueueSection rows={await readRows()} />);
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
  seedQueue(THREE());
  renderInApp(<QueueSection rows={await readRows()} />);
  const [first, second] = rowsShown();

  fireEvent.dragStart(first!);
  fireEvent.dragOver(second!);

  expect(second!.className).toContain("drop-after");
});

it("should move a task up and down past another project's task", async () => {
  seedQueue(THREE());
  renderInApp(<QueueSection rows={await readRows()} />);

  await userEvent.click(screen.getByRole("button", { name: `Move ${ARCHIVE} up` }));

  await waitFor(async () => expect(await fakeOrder()).toEqual(["archive-done-todos", "undo-last-command", "retry-failed-downloads", "colour-output-by-priority"]));

  await userEvent.click(screen.getByRole("button", { name: `Move ${UNDO} down` }));

  await waitFor(async () => expect(await fakeOrder()).toEqual(["archive-done-todos", "retry-failed-downloads", "undo-last-command", "colour-output-by-priority"]));
});

it("should not move the first task up nor the last down", async () => {
  seedQueue(THREE());
  renderInApp(<QueueSection rows={await readRows()} />);
  const [first, , last] = rowsShown();

  expect([
    within(first!).getByRole("button", { name: /up$/ }).hasAttribute("disabled"),
    within(first!).getByRole("button", { name: /down$/ }).hasAttribute("disabled"),
    within(last!).getByRole("button", { name: /up$/ }).hasAttribute("disabled"),
    within(last!).getByRole("button", { name: /down$/ }).hasAttribute("disabled"),
  ]).toEqual([true, false, false, true]);
});

it("should show the refusal and keep the order if a move is refused", async () => {
  seedQueue(THREE());
  const rows = await readRows();
  theFake().refuse("moveInQueue", new Refusal("the queue changed"));
  const { asked } = renderInApp(<QueueSection rows={rows} />);

  await userEvent.click(screen.getByRole("button", { name: `Move ${COLOUR} up` }));

  await waitFor(() => expect(asked.refusals).toHaveLength(1));
  expect(await fakeOrder()).toEqual(["undo-last-command", "retry-failed-downloads", "archive-done-todos", "colour-output-by-priority"]);
});

it("should open the whole queue", async () => {
  seedQueue(THREE());
  const { asked } = renderInApp(<QueueSection rows={await readRows()} />);

  await userEvent.click(screen.getByRole("button", { name: "Whole queue" }));

  expect(asked.dialogs).toEqual([{ name: "queue" }]);
});

it("should show nothing while no task is queued", () => {
  seedQueue([]);
  const { container } = renderInApp(<QueueSection rows={[]} />);

  expect(container).toBeEmptyDOMElement();
});

it("should show a queued task's cost", async () => {
  seedQueue(THREE());
  const rows = await readRows();
  renderInApp(<QueueSection rows={rows.map((row) => ({ ...row, task: { ...row.task, cost_usd: 3.8 } }))} />);

  expect(rowsShown()[0]).toHaveTextContent("$3.80");
});

const entry = (project: string, task: string, extra: Partial<Entry> = {}): Entry => ({ project, task, waiting_since: new Date(TEST_NOW.getTime() - 12 * 60_000).toISOString(), paused: false, problem: undefined, ...extra });

/** todo-cli's three tasks waiting for an agent, queued as the scheduler says (`queue`), at `TEST_NOW`. */
function seedQueue(queue: Entry[]): void {
  startNewFake({
    projects: [
      aFakeProject([
        aFakeTask({ slug: "undo-last-command", description: UNDO, phase: "building" }),
        aFakeTask({ slug: "archive-done-todos", description: ARCHIVE, phase: "planning" }),
        aFakeTask({ slug: "colour-output-by-priority", description: COLOUR, phase: "building" }),
      ]),
    ],
    clock: fakeClock(TEST_NOW),
    scheduler: { max_agents: 2, running: [], queue, usage_limit_resets_at: undefined },
  });
}

async function readRows() {
  const project = await boardProject("todo-cli");
  return boardSections(project.tasks, "todo-cli", await theFake().scheduler(), theClock().now()).queue;
}

const UNDO = "Undo the last command, as long as nothing else changed the todo file since";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";
const COLOUR = "Colour output by priority: high in red, low in grey, when the terminal supports it.";

/** This project's three tasks, with a yarrtube one between the first two and the last. */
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
