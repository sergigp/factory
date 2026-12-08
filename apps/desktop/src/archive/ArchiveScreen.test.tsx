import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type ArchiveQuery, type ArchivedTask } from "../api/factory";
import type { FakeProject } from "../api/fake-project";
import type { FakeTask } from "../api/fake-task";
import { anArchivedFakeTask, aPaidSession } from "../test-support/archived-fake-task-builder";
import { startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderApp, titled } from "../test-support/render-app";
import { fakeDesktopWindow } from "../test-support/fake-shell";

it("should list each archived task with what it took and cost", async () => {
  onWednesdayWith(
    archivedTask({ slug: "pin-todos", number: 12, title: "Pin todos", pull_request_url: "https://github.com/o/r/pull/41", closed_at: closedOn(2026, 11, 3), cost_usd: 31.2, agent_seconds: 11400 }),
    archivedTask({ slug: "remote-sync", number: 7, title: "Remote sync", outcome: "cancelled", closed_at: closedOn(2026, 10, 18) }),
  );

  await openArchive();

  const list = within(await archiveList());
  expect(list.queryByRole("columnheader")).toBeNull();
  expect(taskRows()).toEqual([
    ["Closed", "#12 Pin todos", "3 h 10 m", "$31.20", "✓ Merged on Dec 3rd at 12:00", "PR ↗"],
    ["Cancelled", "#7 Remote sync", "", "", "✕ Cancelled on Nov 18th at 12:00", ""],
  ]);
  expect(list.getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", "https://github.com/o/r/pull/41");
});

it("should name the agent time and the cost of a row under the pointer", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 3), cost_usd: 31.2, agent_seconds: 11400 }));

  await openArchive();

  const list = within(await archiveList());
  expect([list.getByText("3 h 10 m").title, list.getByText("$31.20").title]).toEqual(["Agent time", "Cost"]);
});

it("should head each group with its count and cost", async () => {
  onWednesdayWith(
    archivedTask({ slug: "a", closed_at: closedOn(2026, 11, 6), cost_usd: 31.2 }),
    archivedTask({ slug: "b", closed_at: closedOn(2026, 11, 2), cost_usd: 18.75 }),
    archivedTask({ slug: "c", closed_at: closedOn(2026, 10, 20), cost_usd: 6.3 }),
    archivedTask({ slug: "d", closed_at: closedOn(2025, 9, 20), cost_usd: 1.1 }),
  );

  await openArchive();

  await archiveList();
  expect(groupHeaders()).toEqual(["Last week · 2 tasks · $50", "November · 1 task · $6", "October 2025 · 1 task · $1"]);
});

it("should show the last 30 days", async () => {
  // 34 merged, $897.40 in all: 33 of them at the median $26.20, one at $32.80; each 2 h 40 m.
  onWednesdayWith(
    ...Array.from({ length: 34 }, (_, index) =>
      archivedTask({ slug: `task-${index}`, closed_at: closedOn(2026, 11, 1), cost_usd: index === 0 ? 32.8 : 26.2, agent_seconds: 9600 }),
    ),
  );

  await openArchive();

  expect(await tiles()).toEqual(["34 tasks merged", "$897 spent", "2 h 40 m median agent time", "$26 median per task"]);
  expect(screen.queryByRole("region", { name: "How it works" })).toBeNull();
});

it("should show no medians if no task ended in 30 days", async () => {
  onWednesdayWith(archivedTask({ slug: "long-ago", closed_at: closedOn(2026, 9, 1), cost_usd: 12, agent_seconds: 600 }));

  await openArchive();

  expect(await tiles()).toEqual(["0 tasks merged", "$0 spent", "— median agent time", "— median per task"]);
  expect(screen.getByText("Nothing spent in the last 30 days.")).toBeInTheDocument();
});

it("should say the last 30 days could not be read", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 1) }));
  theFake().refuse("archiveStats", new Refusal("boom"));

  await openArchive();

  expect(await screen.findByText("Could not read the last 30 days: boom")).toBeInTheDocument();
  expect(await archiveList()).toBeInTheDocument();
});

it("should show where the money went by phase", async () => {
  onWednesdayWith(
    anArchivedFakeTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 1) }, [
      aPaidSession("planning", 215.4),
      aPaidSession("building", 466.5),
      aPaidSession("verification", 143.6),
      aPaidSession("publishing", 71.8),
    ]),
  );

  await openArchive();

  const legend = await screen.findByRole("list", { name: "Cost by phase" });
  expect(within(legend).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["Planning 24%", "Building 52%", "Verification 16%", "Publishing 8%"]);
  expect(screen.getByRole("img", { name: "Cost by phase" }).childElementCount).toBe(4);
});

it("should leave out of the money a phase under half a percent", async () => {
  onWednesdayWith(
    anArchivedFakeTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 1) }, [aPaidSession("planning", 100), aPaidSession("building", 299), aPaidSession("review", 1)]),
  );

  await openArchive();

  const legend = await screen.findByRole("list", { name: "Cost by phase" });
  expect(within(legend).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["Planning 25%", "Building 75%"]);
  expect(screen.getByRole("img", { name: "Cost by phase" }).childElementCount).toBe(2);
});

it("should show the board's top bar with the archive current", async () => {
  onWednesdayWith();

  await openArchive();

  const header = within(screen.getByRole("banner"));
  expect(header.getAllByRole("button").map((button) => button.getAttribute("aria-label") ?? button.textContent)).toEqual(["ttodo-cli▾", "Board", "Archive", "Settings", "New task"]);
  expect(header.getByRole("button", { name: "Archive" })).toHaveAttribute("aria-current", "page");
  expect(header.getByRole("button", { name: "Board" })).not.toHaveAttribute("aria-current");
  expect(header.queryByRole("heading")).toBeNull();
});

it("should badge the board tab with the tasks that need you on the archive", async () => {
  onWednesdayWithProjects(aFakeProject([aFakeTask({ slug: "pin-todos", phase: "ready-to-build" })]), yarrtube());
  const user = await openArchive();
  const header = within(screen.getByRole("banner"));

  expect(header.getByRole("button", { name: /^Board/ })).toHaveTextContent(/^Board1$/);

  await user.click(header.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  expect(header.getByRole("button", { name: /^Board/ })).toHaveTextContent(/^Board$/);
});

it("should head the archive with its title only", async () => {
  onWednesdayWith();

  await openArchive();

  const heading = within(screen.getByRole("main")).getByRole("heading", { name: "Archive" });
  expect(heading.parentElement).toHaveTextContent(/^Archive$/);
});

it("should write a row's title as the board does, its number muted", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", number: 12, title: "Pin todos", closed_at: closedOn(2026, 11, 3) }));

  await openArchive();

  const number = await screen.findByText("#12");
  expect([number.className, number.parentElement?.className, number.parentElement?.textContent]).toEqual(["muted", "card-title", "#12 Pin todos"]);
});

it("should show the archive of another project picked in the menu", async () => {
  onWednesdayWithProjects(aFakeProject(), yarrtube());
  const user = await openArchive();

  await user.click(within(screen.getByRole("banner")).getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  await waitFor(() => expect(lastArchiveAsked()).toEqual(["yarrtube", newest({})]));
  expect(screen.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
});

it("should not show the counts of the previous project while the next one's archive is read", async () => {
  onWednesdayWithProjects(aFakeProject([archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 1) })]), yarrtube());
  const user = await openArchive();
  await archiveList();
  theFake().hold("archive");

  const header = within(screen.getByRole("banner"));
  await user.click(header.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  await screen.findByText("Loading…");
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  expect(chips.getAllByRole("button").map((chip) => chip.textContent)).toEqual(["All", "Merged", "Cancelled"]);
});

it("should search the archive", async () => {
  onWednesdayWith(remoteSync(), archivedTask({ slug: "pin-todos", title: "Pin todos", closed_at: closedOn(2026, 11, 1) }));
  const user = await openArchive();
  await archiveList();

  await user.type(screen.getByRole("searchbox", { name: "Search the archive" }), "sync");

  await waitFor(() => expect(taskRows()).toHaveLength(1));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({ search: "sync" })]);
  expect(screen.getByText(titled("Sync todos with a remote server."))).toBeInTheDocument();

  await user.clear(screen.getByRole("searchbox", { name: "Search the archive" }));
  await user.type(screen.getByRole("searchbox", { name: "Search the archive" }), "zzz");

  expect(await screen.findByText("No archived task matches “zzz”.")).toBeInTheDocument();
});

it("should filter the archive by outcome", async () => {
  onWednesdayWith(
    archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 4) }),
    archivedTask({ slug: "tag-todos", closed_at: closedOn(2026, 11, 2) }),
    archivedTask({ slug: "rewrite-in-go", outcome: "closed", closed_at: closedOn(2026, 10, 20) }),
    archivedTask({ slug: "remote-sync", outcome: "cancelled", closed_at: closedOn(2026, 10, 18) }),
    archivedTask({ slug: "web-dashboard", outcome: "cancelled", closed_at: closedOn(2026, 9, 1) }),
  );
  const user = await openArchive();
  await archiveList();
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  expect(chips.getAllByRole("button").map((chip) => [chip.textContent, chip.getAttribute("aria-pressed")])).toEqual([
    ["All 5", "true"],
    ["Merged 2", "false"],
    ["Cancelled 2", "false"],
  ]);

  await user.click(chips.getByRole("button", { name: /^Cancelled/ }));

  await waitFor(() => expect(taskRows().map((cells) => cells[4])).toEqual(["✕ Cancelled on Nov 18th at 12:00", "✕ Cancelled on Oct 1st at 12:00"]));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({ outcome: "cancelled" })]);
  expect(chips.getAllByRole("button").map((chip) => chip.textContent)).toEqual(["All 5", "Merged 2", "Cancelled 2"]);
  expect(chips.getByRole("button", { name: /^Cancelled/ })).toHaveAttribute("aria-pressed", "true");
});

it("should sort the archive by cost and by agent time", async () => {
  onWednesdayWith(
    archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 4), cost_usd: 12, agent_seconds: 600 }),
    archivedTask({ slug: "sort-by-priority", closed_at: closedOn(2026, 10, 30), cost_usd: 48, agent_seconds: 9000 }),
    archivedTask({ slug: "first-release", closed_at: closedOn(2025, 10, 30), cost_usd: 58, agent_seconds: 19800 }),
    archivedTask({ slug: "rewrite-in-go", closed_at: closedOn(2026, 9, 20), cost_usd: 46, agent_seconds: 14100 }),
  );
  const user = await openArchive();
  await archiveList();
  const sort = screen.getByRole("combobox", { name: "Sort" });
  expect(within(sort).getAllByRole("option").map((option) => option.textContent)).toEqual(["Newest first", "Most expensive", "Longest"]);
  const costs = () => taskRows().map((cells) => cells[3]);

  await user.selectOptions(sort, "Most expensive");

  await waitFor(() => expect(costs().slice(0, 3)).toEqual(["$58.00", "$48.00", "$46.00"]));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({ sort: "cost" })]);
  expect(groupHeaders()).toEqual([]);

  await user.selectOptions(sort, "Longest");

  await waitFor(() => expect(taskRows().slice(0, 3).map((cells) => cells[2])).toEqual(["5 h 30 m", "3 h 55 m", "2 h 30 m"]));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({ sort: "longest" })]);

  await user.selectOptions(sort, "Newest first");

  await waitFor(() => expect(groupHeaders()[0]).toMatch(/^Last week · /));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({})]);
});

it("should load older tasks", async () => {
  onWednesdayWith(...sixtyMerged());
  const user = await openArchive();
  await user.selectOptions(screen.getByRole("combobox", { name: "Sort" }), "Most expensive");
  await screen.findByRole("button", { name: "Load older tasks" });

  await user.click(screen.getByRole("button", { name: "Load older tasks" }));

  await waitFor(() => expect(taskRows()).toHaveLength(60));
  expect(lastArchiveAsked()).toEqual(["todo-cli", newest({ sort: "cost", offset: 50 })]);
  expect(screen.queryByRole("button", { name: "Load older tasks" })).toBeNull();
});

it("should load older tasks again after a filter changed while they were read", async () => {
  onWednesdayWith(...sixtyMerged());
  const user = await openArchive();
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  const older = await screen.findByRole("button", { name: "Load older tasks" });
  theFake().hold("archive");
  await user.click(older);
  await user.click(chips.getByRole("button", { name: /^Cancelled/ }));
  act(() => theFake().release("archive"));

  await user.click(chips.getByRole("button", { name: /^All/ }));

  expect(await screen.findByRole("button", { name: "Load older tasks" })).toBeEnabled();
});

it("should open an archived task from its title", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", title: "Pin todos", closed_at: closedOn(2026, 11, 1) }));
  const user = await openArchive();

  await user.click(await screen.findByRole("button", { name: /Pin todos/ }));

  expect(await screen.findByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should open an archived task from its title with the keyboard", async () => {
  onWednesdayWith(remoteSync());
  const user = await openArchive();
  await archiveList();
  screen.getByRole("combobox", { name: "Sort" }).focus();

  await user.tab();

  expect(screen.getByRole("button", { name: /Sync todos with a remote server/ })).toHaveFocus();

  await user.keyboard("{Enter}");

  expect(await screen.findByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should open the pull request without opening the task", async () => {
  const desktop = fakeDesktopWindow();
  onWednesdayWith(archivedTask({ slug: "pin-todos", pull_request_url: "https://github.com/o/r/pull/41", closed_at: closedOn(2026, 11, 1) }));
  const user = await openArchive();

  await user.click(await screen.findByRole("link", { name: "PR ↗" }));
  await user.keyboard("{Enter}");

  await waitFor(() => expect(desktop.opened).toEqual(["https://github.com/o/r/pull/41", "https://github.com/o/r/pull/41"]));
  expect(screen.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
});

it("should open an archived task and come back to the archive", async () => {
  onWednesdayWith(remoteSync());
  const user = await openArchive();

  await user.click(await screen.findByRole("button", { name: /Sync todos with a remote server/ }));
  await screen.findByRole("heading", { name: "Activity" });
  await user.click(screen.getByRole("button", { name: "Archive" }));

  expect(await screen.findByRole("heading", { name: "Archive" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: /^Board/ })).not.toBeNull();
});

it("should go back to the board from the board tab", async () => {
  onWednesdayWith(aFakeTask({ slug: "pin-todos", phase: "ready-to-build" }));
  const user = await openArchive();

  await user.click(screen.getByRole("button", { name: /^Board/ }));

  expect(await screen.findByRole("heading", { name: "Needs you" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /^Board/ })).toHaveAttribute("aria-current", "page");
});

it("should say the archive is empty", async () => {
  onWednesdayWith();

  await openArchive();

  expect(await screen.findByText("No archived tasks yet. Tasks closed or cancelled more than 3 days ago show here.")).toBeInTheDocument();
});

it("should say no archived task ended the way the chip asks", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", title: "Pin todos", closed_at: closedOn(2026, 10, 20) }));
  const user = await openArchive();
  await screen.findByText(titled("Pin todos"));

  await user.click(within(screen.getByRole("group", { name: "Filter the archive" })).getByRole("button", { name: /^Cancelled/ }));

  expect(await screen.findByText("No archived task ended this way.")).toBeInTheDocument();
});

it("should say the archive could not be read", async () => {
  onWednesdayWith(archivedTask({ slug: "pin-todos", closed_at: closedOn(2026, 11, 1) }));
  theFake().refuse("archive", new Refusal("boom"));

  await openArchive();

  expect(await screen.findByText("Could not read the archive: boom")).toBeInTheDocument();
  expect(screen.getByRole("complementary", { name: "Archive summary" })).toBeInTheDocument();
});

/** Wednesday 9 December 2026, noon. */
const WEDNESDAY = new Date(2026, 11, 9, 12, 0);

/** A new fake at noon on Wednesday 9 December 2026, whose project todo-cli
 * holds only `tasks`. */
function onWednesdayWith(...tasks: FakeTask[]): void {
  onWednesdayWithProjects(aFakeProject(tasks));
}

/** A new fake at noon on Wednesday 9 December 2026, whose board holds only `projects`. */
function onWednesdayWithProjects(...projects: FakeProject[]): void {
  startNewFake({ projects, clock: fakeClock(WEDNESDAY) });
}

/** The project yarrtube, with nothing archived. */
function yarrtube(): FakeProject {
  return aFakeProject([], { name: "yarrtube", repository: "~/dev/personal/yarrtube" });
}

/** A task cancelled on 18 November, untitled, named by its description. */
function remoteSync(): FakeTask {
  return archivedTask({ slug: "remote-sync", title: undefined, description: "Sync todos with a remote server.", outcome: "cancelled", closed_at: closedOn(2026, 10, 18) });
}

/** Sixty tasks merged on 20 November, #1 to #60, that cost nothing. */
function sixtyMerged(): FakeTask[] {
  return Array.from({ length: 60 }, (_, index) => archivedTask({ slug: `task-${index + 1}`, number: index + 1, title: `Task ${index + 1}`, closed_at: closedOn(2026, 10, 20) }));
}

/** What the archive was last asked: the project and the query. */
function lastArchiveAsked() {
  return theFake().calls("archive").at(-1)?.args;
}

/** The query of the first page of the archive, newest first, unless `query` says otherwise. */
function newest(query: ArchiveQuery): ArchiveQuery {
  return { search: undefined, outcome: undefined, sort: "newest", offset: 0, limit: 50, ...query };
}

/** Noon of a local day; `month` is 0-based. */
function closedOn(year: number, month: number, day: number): string {
  return new Date(year, month, day, 12, 0).toISOString();
}

/** A task of the fake's archive, listed as `task` says. */
function archivedTask(task: Partial<ArchivedTask> & Pick<ArchivedTask, "slug" | "closed_at">): FakeTask {
  return anArchivedFakeTask(task);
}

/** The list of archived tasks, once read. */
function archiveList(): Promise<HTMLElement> {
  return screen.findByRole("region", { name: "Archived tasks" });
}

/** The text of each column of each task row: phase, title, agent time, cost, how it ended, pull request. */
function taskRows(): string[][] {
  const list = screen.queryByRole("region", { name: "Archived tasks" });
  if (list === null) {
    return [];
  }
  return within(list)
    .queryAllByRole("listitem")
    .map((row) => [...row.children].map((cell) => cell.textContent ?? ""));
}

/** The heading of each group of the list, in order. */
function groupHeaders(): (string | undefined)[] {
  const list = screen.queryByRole("region", { name: "Archived tasks" });
  return list === null ? [] : within(list).queryAllByRole("heading").map((heading) => heading.textContent ?? undefined);
}

/** The text of each "Last 30 days" tile, once read. */
async function tiles(): Promise<(string | undefined)[]> {
  const list = await screen.findByRole("list", { name: "Last 30 days" });
  return within(list)
    .getAllByRole("listitem")
    .map((tile) => tile.textContent);
}

async function openArchive(): Promise<ReturnType<typeof userEvent.setup>> {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "Archive" }));
  await screen.findByRole("heading", { name: "Archive" });
  return user;
}
