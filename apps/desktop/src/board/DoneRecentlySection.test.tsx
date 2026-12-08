import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { HistoryEntry, Phase, PullRequestStatus, Task } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { anArchivedFakeTask, aPaidSession } from "../test-support/archived-fake-task-builder";
import { TEST_NOW, boardProject, startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { DoneRecentlySection } from "./DoneRecentlySection";

it("should show the tasks closed or cancelled today and how they ended", async () => {
  seed(mergedToday(), cancelledToday());
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const rows = screen.getAllByRole("listitem");
  expect(rows.map((row) => [within(row).getByText(/^(Closed|Cancelled)$/).textContent, within(row).getAllByRole("button")[0]?.textContent?.replace(/^#\d+ /, "")])).toEqual([
    ["Closed", PIN],
    ["Cancelled", REMIND],
  ]);
  expect(within(rows[0]!).getByText("✓ Merged at 11:40")).toBeInTheDocument();
});

it("should show only when it closed if the pull request closed without a merge", async () => {
  seed(mergedToday({ state: "closed", review: "none", up_to_date: true, checks: [] }));
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const row = screen.getAllByRole("listitem")[0]!;

  expect(within(row).getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", PIN_PULL_REQUEST);
  expect(within(row).getByText("Closed at 11:40")).toBeInTheDocument();
  expect(within(row).queryByText(/Merged|Cancelled|✓|✕/)).toBeNull();
});

it("should show when it merged and the pull request button for a merged task", async () => {
  seed(mergedToday());
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const row = within(screen.getAllByRole("listitem")[0]!);

  expect(row.getByText("Closed")).toBeInTheDocument();
  expect(row.getByText("✓ Merged at 11:40")).toBeInTheDocument();
  expect(row.getByRole("link", { name: "PR ↗" }).querySelector("svg")).not.toBeNull();
  expect(row.queryByText("Merged")).toBeNull();
});

it("should show cancelled and the cancelled badge for a cancelled task", async () => {
  seed(cancelledToday());
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const row = within(screen.getAllByRole("listitem")[0]!);

  expect(row.getByText("Cancelled")).toBeInTheDocument();
  expect(row.getByText("✕ Cancelled at 11:20")).toBeInTheDocument();
  expect(row.queryByRole("link")).toBeNull();
});

it("should show a thumbnail of each image next to the title, opening it at full size", async () => {
  seed(withImages(mergedToday(), ["01-sketch.png", "02-flow.png"]));
  const user = userEvent.setup();
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const images = within(screen.getByRole("group", { name: "Images" }));
  await user.click(images.getByRole("button", { name: "Open 01-sketch.png" }));

  expect([images.getAllByRole("button").map((button) => button.getAttribute("aria-label")), screen.getByRole("dialog", { name: "01-sketch.png" }) !== null]).toEqual([
    ["Open 01-sketch.png", "Open 02-flow.png"],
    true,
  ]);
});

it("should leave out tasks closed before the last three days", async () => {
  seed(mergedToday(), cancelledToday(), anArchivedFakeTask({ slug: "add-done-command", closed_at: minutesAgo(3 * 24 * 60) }));
  const project = await boardProject("todo-cli");
  const sections = boardSections(project.tasks, "todo-cli", undefined, TEST_NOW);

  expect(sections.doneRecently.map((task) => task.slug).sort()).toEqual(["pin-todos", "todo-reminders"]);
  expect(project.tasks.filter((task) => task.phase === "closed" || task.phase === "cancelled")).toHaveLength(2);
});

it("should show the agent time and cost of a task done recently, as the archive does", async () => {
  seed(anArchivedFakeTask({ slug: "add-done-command", closed_at: minutesAgo(30) }, [aPaidSession("building", 4, 1500)]));
  renderInApp(<DoneRecentlySection tasks={await doneRecently()} />);

  const row = within(screen.getAllByRole("listitem")[0]!);

  expect([row.getByTitle("Agent time").textContent, row.getByTitle("Cost").textContent]).toEqual(["25 m", "$4.00"]);
});

const PIN = "Pin a todo to the top of the list.";
const PIN_PULL_REQUEST = "https://github.com/o/todo-cli/pull/41";
const REMIND = "Remind me of what is due.";
const MERGED: PullRequestStatus = { state: "merged", review: "approved", up_to_date: true, checks: [] };

/** The test's board: todo-cli holding `tasks`, at `TEST_NOW` (noon). */
function seed(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

/** The board's tasks done today, as the board shows them. */
async function doneRecently(): Promise<readonly Task[]> {
  const project = await boardProject("todo-cli");
  return boardSections(project.tasks, "todo-cli", undefined, TEST_NOW).doneRecently;
}

function minutesAgo(minutes: number): string {
  return new Date(TEST_NOW.getTime() - minutes * 60_000).toISOString();
}

/** `pin-todos`, closed 20 minutes ago (11:40) with its pull request as `status` says: merged unless given. */
function mergedToday(status: PullRequestStatus = MERGED): FakeTask {
  const at = minutesAgo(20);
  return aFakeTask(
    { slug: "pin-todos", description: PIN, phase: "closed", pull_request_url: PIN_PULL_REQUEST, pull_request_status: status, updated_at: at },
    { history: [ended(at, "closed", "review", "closed")] },
  );
}

/** `todo-reminders`, cancelled 40 minutes ago (11:20) while planning. */
function cancelledToday(): FakeTask {
  const at = minutesAgo(40);
  return aFakeTask({ slug: "todo-reminders", description: REMIND, phase: "cancelled", updated_at: at }, { history: [ended(at, "cancelled", "planning", "cancelled")] });
}

function ended(at: string, event: string, from: Phase, to: Phase): HistoryEntry {
  return { at, event, from, to, note: undefined };
}

/** `fake` with a one-pixel PNG attached under each of `names`. */
function withImages(fake: FakeTask, names: string[]): FakeTask {
  return {
    ...fake,
    attachments: names.map((name) => ({ name, media_type: "image/png", bytes: 1, path: `attachments/${name}` })),
    images: Object.fromEntries(names.map((name) => [name, new Blob([new Uint8Array([0])], { type: "image/png" })])),
  };
}
