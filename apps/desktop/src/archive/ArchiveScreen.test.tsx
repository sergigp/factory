import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { Refusal, type Archive, type ArchiveStats, type ArchivedTask } from "../api/factory";
import { startNewFake, theFake } from "../test-support/fake-board";
import { renderApp, titled } from "../test-support/render-app";

afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

it("should list each archived task with what it took and cost", async () => {
  onWednesday();
  vi.spyOn(theFake(), "archive").mockResolvedValue(
    listed(
      archivedTask({ slug: "pin-todos", number: 12, title: "Pin todos", pull_request_url: "https://github.com/o/r/pull/41", closed_at: closedOn(2026, 11, 3), cost_usd: 31.2, agent_seconds: 11400 }),
      archivedTask({ slug: "remote-sync", number: 7, title: "Remote sync", outcome: "cancelled", closed_at: closedOn(2026, 10, 18) }),
    ),
  );

  await openArchive();

  const table = within(await screen.findByRole("table", { name: "Archived tasks" }));
  expect(table.getAllByRole("columnheader").map((header) => header.textContent)).toEqual(["Task", "Outcome", "PR", "Took", "Cost", "Closed"]);
  expect(taskRows()).toEqual([
    ["#12 Pin todos", "✓ Merged", "PR ↗", "3 h 10 m", "$31.20", "Thu 3 Dec"],
    ["#7 Remote sync", "✕ Cancelled", "—", "—", "$0.00", "18 Nov"],
  ]);
  expect(table.getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", "https://github.com/o/r/pull/41");
});

it("should head each group with its count and cost", async () => {
  onWednesday();
  vi.spyOn(theFake(), "archive").mockResolvedValue(
    listed(
      archivedTask({ slug: "a", closed_at: closedOn(2026, 11, 8), cost_usd: 31.2 }),
      archivedTask({ slug: "b", closed_at: closedOn(2026, 11, 2), cost_usd: 18.75 }),
      archivedTask({ slug: "c", closed_at: closedOn(2026, 11, 2), cost_usd: 6.3 }),
      archivedTask({ slug: "d", closed_at: closedOn(2025, 9, 20), cost_usd: 1.1 }),
    ),
  );

  await openArchive();

  await screen.findByRole("table");
  expect(groupHeaders()).toEqual(["This week · 1 task · $31", "Last week · 2 tasks · $25", "October 2025 · 1 task · $1"]);
});

it("should show the last 30 days", async () => {
  vi.spyOn(theFake(), "archiveStats").mockResolvedValue(
    stats({ tasks_merged: 34, spent_usd: 897.4, median_agent_seconds: 9600, median_cost_usd: 26.2 }),
  );

  await openArchive();

  expect(await tiles()).toEqual(["34 tasks merged", "$897 spent", "2 h 40 m median agent time", "$26 median per task"]);
  expect(screen.getByRole("region", { name: "How it works" })).toHaveTextContent(
    "Tasks move here the day after they're closed or cancelled. Open one to read its request, plan, decisions and cost. A cancelled task can be copied into a new one.",
  );
});

it("should show no medians if no task ended in 30 days", async () => {
  vi.spyOn(theFake(), "archiveStats").mockResolvedValue(stats({}));

  await openArchive();

  expect(await tiles()).toEqual(["0 tasks merged", "$0 spent", "— median agent time", "— median per task"]);
  expect(screen.getByText("Nothing spent in the last 30 days.")).toBeInTheDocument();
});

it("should say the last 30 days could not be read", async () => {
  vi.spyOn(theFake(), "archiveStats").mockRejectedValue(new Refusal("boom"));

  await openArchive();

  expect(await screen.findByText("Could not read the last 30 days: boom")).toBeInTheDocument();
  expect(await screen.findByRole("table")).toBeInTheDocument();
});

it("should show where the money went by phase", async () => {
  vi.spyOn(theFake(), "archiveStats").mockResolvedValue(
    stats({ spent_usd: 897.3, cost_by_phase: { planning: 215.4, building: 466.5, verification: 143.6, publishing: 71.8, review: 0 } }),
  );

  await openArchive();

  const legend = await screen.findByRole("list", { name: "Cost by phase" });
  expect(within(legend).getAllByRole("listitem").map((item) => item.textContent)).toEqual(["Planning 24%", "Building 52%", "Verification 16%", "Publishing 8%"]);
  expect(screen.getByRole("img", { name: "Cost by phase" }).childElementCount).toBe(4);
});

it("should show the archive header like the board's", async () => {
  const asked = vi.spyOn(theFake(), "archive");

  const user = await openArchive();

  const header = within(screen.getByRole("banner"));
  expect(header.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
  expect(header.getByText("tasks closed or cancelled before today")).toBeInTheDocument();
  expect(header.getAllByRole("button").map((button) => button.textContent)).toEqual(["Board", "ttodo-cli▾", "Archive", "Settings", "New task"]);

  await user.click(header.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  await waitFor(() => expect(asked).toHaveBeenLastCalledWith("yarrtube", expect.anything()));
  expect(screen.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
});

it("should not show the counts of the previous project while the next one's archive is read", async () => {
  onWednesday();
  const user = await openArchive();
  await screen.findByRole("table");
  const read = theFake().archive.bind(theFake());
  vi.spyOn(theFake(), "archive").mockImplementation((project, query) => (project === "yarrtube" ? new Promise(() => {}) : read(project, query)));

  const header = within(screen.getByRole("banner"));
  await user.click(header.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  await screen.findByText("Loading…");
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  expect(chips.getAllByRole("button").map((chip) => chip.textContent)).toEqual(["All", "Merged", "Cancelled"]);
});

it("should search the archive", async () => {
  onWednesday();
  const asked = vi.spyOn(theFake(), "archive");
  const user = await openArchive();
  await screen.findByRole("table");

  await user.type(screen.getByRole("searchbox", { name: "Search the archive" }), "sync");

  await waitFor(() => expect(taskRows()).toHaveLength(1));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: "sync", outcome: undefined, sort: "newest", offset: 0, limit: 50 });
  expect(screen.getByRole("button", { name: titled("Sync todos with a remote server.") })).toBeInTheDocument();

  await user.clear(screen.getByRole("searchbox", { name: "Search the archive" }));
  await user.type(screen.getByRole("searchbox", { name: "Search the archive" }), "zzz");

  expect(await screen.findByText("No archived task matches “zzz”.")).toBeInTheDocument();
});

it("should filter the archive by outcome", async () => {
  onWednesday();
  const asked = vi.spyOn(theFake(), "archive");
  const user = await openArchive();
  await screen.findByRole("table");
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  expect(chips.getAllByRole("button").map((chip) => [chip.textContent, chip.getAttribute("aria-pressed")])).toEqual([
    ["All 13", "true"],
    ["Merged 7", "false"],
    ["Cancelled 5", "false"],
  ]);

  await user.click(chips.getByRole("button", { name: /^Cancelled/ }));

  await waitFor(() => expect(taskRows().map((cells) => cells[1])).toEqual(Array(5).fill("✕ Cancelled")));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: "cancelled", sort: "newest", offset: 0, limit: 50 });
  expect(chips.getAllByRole("button").map((chip) => chip.textContent)).toEqual(["All 13", "Merged 7", "Cancelled 5"]);
  expect(chips.getByRole("button", { name: /^Cancelled/ })).toHaveAttribute("aria-pressed", "true");
});

it("should sort the archive by cost and by agent time", async () => {
  onWednesday();
  const asked = vi.spyOn(theFake(), "archive");
  const user = await openArchive();
  await screen.findByRole("table");
  const sort = screen.getByRole("combobox", { name: "Sort" });
  expect(within(sort).getAllByRole("option").map((option) => option.textContent)).toEqual(["Newest first", "Most expensive", "Longest"]);
  const costs = () => taskRows().map((cells) => cells[4]);

  await user.selectOptions(sort, "Most expensive");

  await waitFor(() => expect(costs().slice(0, 3)).toEqual(["$58.00", "$48.00", "$46.00"]));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: undefined, sort: "cost", offset: 0, limit: 50 });
  expect(groupHeaders()).toEqual([]);

  await user.selectOptions(sort, "Longest");

  await waitFor(() => expect(taskRows().slice(0, 3).map((cells) => cells[3])).toEqual(["5 h 30 m", "3 h 55 m", "2 h 50 m"]));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: undefined, sort: "longest", offset: 0, limit: 50 });

  await user.selectOptions(sort, "Newest first");

  await waitFor(() => expect(groupHeaders()[0]).toMatch(/^This week · /));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: undefined, sort: "newest", offset: 0, limit: 50 });
});

it("should load older tasks", async () => {
  onWednesday();
  const row = (index: number): ArchivedTask => ({
    slug: `task-${index}`,
    number: index,
    title: `Task ${index}`,
    description: "d",
    outcome: "merged",
    pull_request_url: null,
    closed_at: new Date(2026, 10, 20, 12, 0).toISOString(),
    cost_usd: 0,
    agent_seconds: 0,
  });
  const page = (from: number, count: number, more: boolean): Archive => ({
    tasks: Array.from({ length: count }, (_, index) => row(from + index)),
    counts: { all: 60, merged: 60, closed: 0, cancelled: 0 },
    more,
  });
  const asked = vi.spyOn(theFake(), "archive").mockImplementation((_project, query) => Promise.resolve(query?.offset === 50 ? page(51, 10, false) : page(1, 50, true)));
  const user = await openArchive();
  await user.selectOptions(screen.getByRole("combobox", { name: "Sort" }), "Most expensive");
  await screen.findByRole("button", { name: "Load older tasks" });

  await user.click(screen.getByRole("button", { name: "Load older tasks" }));

  await waitFor(() => expect(taskRows()).toHaveLength(60));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: undefined, sort: "cost", offset: 50, limit: 50 });
  expect(screen.queryByRole("button", { name: "Load older tasks" })).toBeNull();
});

it("should load older tasks again after a filter changed while they were read", async () => {
  onWednesday();
  const row = (index: number): ArchivedTask => ({
    slug: `task-${index}`,
    number: index,
    title: `Task ${index}`,
    description: "d",
    outcome: "merged",
    pull_request_url: null,
    closed_at: new Date(2026, 10, 20, 12, 0).toISOString(),
    cost_usd: 0,
    agent_seconds: 0,
  });
  const page = (from: number, count: number, more: boolean): Archive => ({
    tasks: Array.from({ length: count }, (_, index) => row(from + index)),
    counts: { all: 60, merged: 60, closed: 0, cancelled: 0 },
    more,
  });
  let answerOlder: (archive: Archive) => void = () => undefined;
  vi.spyOn(theFake(), "archive").mockImplementation((_project, query) =>
    query?.offset === 50 ? new Promise<Archive>((resolve) => (answerOlder = resolve)) : Promise.resolve(page(1, 50, true)),
  );
  const user = await openArchive();
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  await user.click(await screen.findByRole("button", { name: "Load older tasks" }));
  await user.click(chips.getByRole("button", { name: /^Cancelled/ }));
  answerOlder(page(51, 10, false));

  await user.click(chips.getByRole("button", { name: /^All/ }));

  expect(await screen.findByRole("button", { name: "Load older tasks" })).toBeEnabled();
});

it("should open an archived task and come back to the archive", async () => {
  onWednesday();
  const user = await openArchive();

  await user.click(await screen.findByRole("button", { name: titled("Sync todos with a remote server.") }));
  await screen.findByRole("heading", { name: "Activity" });
  await user.click(screen.getByRole("button", { name: "Archive" }));

  expect(await screen.findByRole("heading", { name: "Archive" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Board" })).not.toBeNull();
});

it("should go back to the board from the archive", async () => {
  const user = await openArchive();

  await user.click(screen.getByRole("button", { name: "Board" }));

  expect(await screen.findByRole("button", { name: "New task" })).toBeInTheDocument();
});

it("should say the archive is empty", async () => {
  vi.spyOn(theFake(), "archive").mockResolvedValue({ tasks: [], counts: { all: 0, merged: 0, closed: 0, cancelled: 0 }, more: false });

  await openArchive();

  expect(await screen.findByText("No archived tasks yet. Tasks closed or cancelled before today show here.")).toBeInTheDocument();
});

it("should say no archived task ended the way the chip asks", async () => {
  const merged: ArchivedTask = {
    slug: "pin-todos",
    number: 1,
    title: "Pin todos",
    description: "d",
    outcome: "merged",
    pull_request_url: null,
    closed_at: new Date(2026, 10, 20, 12, 0).toISOString(),
    cost_usd: 0,
    agent_seconds: 0,
  };
  vi.spyOn(theFake(), "archive").mockImplementation((_project, query) => Promise.resolve({
    tasks: query?.outcome === "cancelled" ? [] : [merged],
    counts: { all: 1, merged: 1, closed: 0, cancelled: 0 },
    more: false,
  }));
  const user = await openArchive();
  await screen.findByRole("button", { name: titled("Pin todos") });

  await user.click(within(screen.getByRole("group", { name: "Filter the archive" })).getByRole("button", { name: /^Cancelled/ }));

  expect(await screen.findByText("No archived task ended this way.")).toBeInTheDocument();
});

it("should say the archive could not be read", async () => {
  vi.spyOn(theFake(), "archive").mockRejectedValue(new Refusal("boom"));

  await openArchive();

  expect(await screen.findByText("Could not read the archive: boom")).toBeInTheDocument();
  expect(screen.getByRole("region", { name: "How it works" })).toBeInTheDocument();
});

/** Wednesday 9 December 2026, noon, then a new fake on the sample board as it stands then. */
function onWednesday(): void {
  vi.useFakeTimers({ now: new Date(2026, 11, 9, 12, 0), toFake: ["Date"] });
  startNewFake();
}

/** Noon of a local day; `month` is 0-based. */
function closedOn(year: number, month: number, day: number): string {
  return new Date(year, month, day, 12, 0).toISOString();
}

function archivedTask(task: Partial<ArchivedTask> & Pick<ArchivedTask, "slug">): ArchivedTask {
  return {
    number: 1,
    title: task.slug,
    description: "d",
    outcome: "merged",
    pull_request_url: null,
    closed_at: closedOn(2026, 10, 20),
    cost_usd: 0,
    agent_seconds: 0,
    ...task,
  };
}

function listed(...tasks: ArchivedTask[]): Archive {
  return { tasks, counts: { all: tasks.length, merged: tasks.length, closed: 0, cancelled: 0 }, more: false };
}

/** The cells of each task row, group headers left out. */
function taskRows(): (string | null)[][] {
  return screen
    .queryAllByRole("row")
    .map((row) => within(row).queryAllByRole("cell").map((cell) => cell.textContent))
    .filter((cells) => cells.length > 0);
}

/** The heading of each group of the table, in order. */
function groupHeaders(): (string | null)[] {
  return screen.queryAllByRole("rowheader").map((header) => header.textContent);
}

function stats(over: Partial<ArchiveStats>): ArchiveStats {
  return {
    tasks_merged: 0,
    spent_usd: 0,
    median_agent_seconds: null,
    median_cost_usd: null,
    cost_by_phase: { planning: 0, building: 0, verification: 0, publishing: 0, review: 0 },
    ...over,
  };
}

/** The text of each "Last 30 days" tile, once read. */
async function tiles(): Promise<(string | null)[]> {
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
