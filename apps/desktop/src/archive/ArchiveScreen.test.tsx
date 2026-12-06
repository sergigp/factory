import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { Refusal, type Archive, type ArchivedTask } from "../api/factory";
import { theFake } from "../test-support/fake-board";
import { renderApp, titled } from "../test-support/render-app";

afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

/** Wednesday 9 December 2026, noon, before the fake's sample data is made. */
function onWednesday(): void {
  vi.useFakeTimers({ now: new Date(2026, 11, 9, 12, 0), toFake: ["Date"] });
  theFake().reset();
}

async function openArchive(): Promise<ReturnType<typeof userEvent.setup>> {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "Archive" }));
  await screen.findByRole("heading", { name: "Archive" });
  return user;
}

it("should list archived tasks grouped by week and month", async () => {
  onWednesday();

  await openArchive();

  const thisWeek = await screen.findByRole("region", { name: "This week" });
  const groups = screen.getAllByRole("region").map((group) => [group.getAttribute("aria-label"), within(group).getByRole("heading", { level: 2 }).nextElementSibling?.textContent]);
  expect(groups).toEqual([
    ["This week", "2"],
    ["Last week", "6"],
    ["November 2026", "1"],
    ["October 2026", "2"],
    ["September 2026", "1"],
    ["November 2025", "1"],
  ]);
  const row = within(thisWeek).getByRole("button", { name: titled("Export the todos as a markdown checklist.") }).closest("li")!;
  expect([row.textContent, within(row).getByRole("link", { name: "PR #38 ↗" }).getAttribute("href")]).toEqual([
    expect.stringMatching(/^#\d+ Export the todos as a markdown checklist\.mergedPR #38 ↗8 Dec$/),
    "https://github.com/sample/todo-cli/pull/38",
  ]);
  expect(screen.getByRole("complementary", { name: "How it works" })).toHaveTextContent("Tasks closed or cancelled before today move here by themselves.");
});

it("should show the archive header like the board's", async () => {
  const asked = vi.spyOn(theFake(), "archive");

  const user = await openArchive();

  const header = within(screen.getByRole("banner"));
  expect(header.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
  expect(header.getByText("tasks closed or cancelled before today")).toBeInTheDocument();
  expect(header.getAllByRole("button").map((button) => button.textContent)).toEqual(["Board", "todo-cli", "Archive", "Settings", "New task"]);

  await user.click(header.getByRole("button", { name: "todo-cli" }));
  await user.click(screen.getByRole("menuitemradio", { name: /^yarrtube/ }));

  await waitFor(() => expect(asked).toHaveBeenLastCalledWith("yarrtube", expect.anything()));
  expect(screen.getByRole("heading", { name: "Archive" })).toBeInTheDocument();
});

it("should search the archive", async () => {
  onWednesday();
  const asked = vi.spyOn(theFake(), "archive");
  const user = await openArchive();
  await screen.findByRole("region", { name: "This week" });

  await user.type(screen.getByRole("searchbox", { name: "Search the archive" }), "sync");

  await waitFor(() => expect(screen.getAllByRole("region").map((group) => group.getAttribute("aria-label"))).toEqual(["Last week"]));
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
  await screen.findByRole("region", { name: "This week" });
  const chips = within(screen.getByRole("group", { name: "Filter the archive" }));
  expect(chips.getAllByRole("button").map((chip) => [chip.textContent, chip.getAttribute("aria-pressed")])).toEqual([
    ["All 13", "true"],
    ["Merged 7", "false"],
    ["Cancelled 5", "false"],
  ]);

  await user.click(chips.getByRole("button", { name: /^Cancelled/ }));

  await waitFor(() => expect(screen.getAllByRole("listitem").map((row) => within(row).getByText(/^(merged|cancelled|PR closed)$/).textContent)).toEqual(Array(5).fill("cancelled")));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: "cancelled", sort: "newest", offset: 0, limit: 50 });
  expect(chips.getAllByRole("button").map((chip) => chip.textContent)).toEqual(["All 13", "Merged 7", "Cancelled 5"]);
  expect(chips.getByRole("button", { name: /^Cancelled/ })).toHaveAttribute("aria-pressed", "true");
});

it("should offer only newest first as the sort", async () => {
  await openArchive();

  const sort = screen.getByRole("combobox", { name: "Sort" });

  expect(within(sort).getAllByRole("option").map((option) => option.textContent)).toEqual(["Newest first"]);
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
  const asked = vi.spyOn(theFake(), "archive").mockImplementation(async (_project, query) => (query?.offset === 50 ? page(51, 10, false) : page(1, 50, true)));
  const user = await openArchive();
  await screen.findByRole("button", { name: "Load older tasks" });

  await user.click(screen.getByRole("button", { name: "Load older tasks" }));

  await waitFor(() => expect(screen.getAllByRole("listitem")).toHaveLength(60));
  expect(asked).toHaveBeenLastCalledWith("todo-cli", { search: undefined, outcome: undefined, sort: "newest", offset: 50, limit: 50 });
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
  vi.spyOn(theFake(), "archive").mockImplementation(async (_project, query) => ({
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
  expect(screen.getByRole("complementary", { name: "How it works" })).toBeInTheDocument();
});
