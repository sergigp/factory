import { act, renderHook, waitFor } from "@testing-library/react";
import { expect, it } from "vitest";
import type { ArchivedTask, ArchiveOutcome, ArchiveSort } from "../api/factory";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { anArchivedFakeTask } from "../test-support/archived-fake-task-builder";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { withFactory } from "../test-support/render-with-factory";
import type { Loaded } from "./loaded";
import { ARCHIVE_PAGE, useArchive, type ArchiveList } from "./use-archive";

it("should read the first page of the archive", async () => {
  onArchiveOf(2);
  const { result } = renderArchive();
  const before = shown(result.current);

  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  expect([before, shown(result.current)]).toEqual([
    { loaded: { status: "loading" }, loadingMore: false },
    { loaded: { status: "loaded", value: { tasks: archivedTasks(2), counts: { all: 2, merged: 2, closed: 0, cancelled: 0 }, more: false } }, loadingMore: false },
  ]);
  expect(theFake().calls("archive")).toEqual([
    { verb: "archive", args: ["todo-cli", { search: undefined, outcome: undefined, sort: "newest", offset: 0, limit: ARCHIVE_PAGE }] },
  ]);
});

it("should ask for the search, outcome and sort given, without a blank search", async () => {
  onArchiveOf(1);
  const { result, rerender } = renderArchive({ search: "   ", outcome: "merged", sort: "cost" });
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  rerender({ search: "task 1", outcome: "closed", sort: "longest" });
  await waitFor(() => expect(theFake().calls("archive")).toHaveLength(2));

  expect(theFake().calls("archive")).toEqual([
    { verb: "archive", args: ["todo-cli", { search: undefined, outcome: "merged", sort: "cost", offset: 0, limit: ARCHIVE_PAGE }] },
    { verb: "archive", args: ["todo-cli", { search: "task 1", outcome: "closed", sort: "longest", offset: 0, limit: ARCHIVE_PAGE }] },
  ]);
});

it("should show loading, not the answer before, while a new search is read", async () => {
  onArchiveOf(2);
  const { result, rerender } = renderArchive();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  theFake().hold("archive");

  rerender({ search: "task-01", outcome: undefined, sort: "newest" });
  const searching = shown(result.current);
  act(() => theFake().release("archive"));
  await waitFor(() => expect(result.current.loaded).not.toEqual({ status: "loading" }));

  expect([searching, shown(result.current)]).toEqual([
    { loaded: { status: "loading" }, loadingMore: false },
    { loaded: { status: "loaded", value: { tasks: [archivedTask(1)], counts: { all: 1, merged: 1, closed: 0, cancelled: 0 }, more: false } }, loadingMore: false },
  ]);
});

it("should fail to read the archive in the factory's words", async () => {
  startNewFake({ projects: [aFakeProject()], clock: fakeClock(TEST_NOW), failing: { archive: new Error("the factory is not running") } });
  const { result } = renderArchive();

  await waitFor(() => expect(shown(result.current)).toEqual({ loaded: { status: "failed", message: "the factory is not running" }, loadingMore: false }));
});

it("should add the next page after the tasks shown", async () => {
  onArchiveOf(ARCHIVE_PAGE + 2);
  const { result } = renderArchive();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  const first = shown(result.current);
  theFake().hold("archive");

  act(() => result.current.loadMore());
  const loadingMore = shown(result.current);
  act(() => theFake().release("archive"));
  await waitFor(() => expect(result.current.loadingMore).toEqual(false));

  const counts = { all: ARCHIVE_PAGE + 2, merged: ARCHIVE_PAGE + 2, closed: 0, cancelled: 0 };
  expect([first, loadingMore, shown(result.current)]).toEqual([
    { loaded: { status: "loaded", value: { tasks: archivedTasks(ARCHIVE_PAGE + 2).slice(0, ARCHIVE_PAGE), counts, more: true } }, loadingMore: false },
    { loaded: { status: "loaded", value: { tasks: archivedTasks(ARCHIVE_PAGE + 2).slice(0, ARCHIVE_PAGE), counts, more: true } }, loadingMore: true },
    { loaded: { status: "loaded", value: { tasks: archivedTasks(ARCHIVE_PAGE + 2), counts, more: false } }, loadingMore: false },
  ]);
  expect(theFake().calls("archive").map((call) => call.args[1]?.offset)).toEqual([0, ARCHIVE_PAGE]);
});

it("should ask for the next page once while it is read", async () => {
  onArchiveOf(ARCHIVE_PAGE + 1);
  const { result } = renderArchive();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  theFake().hold("archive");

  act(() => result.current.loadMore());
  act(() => result.current.loadMore());

  expect(theFake().calls("archive").map((call) => call.args[1]?.offset)).toEqual([0, ARCHIVE_PAGE]);
});

it("should skip loading more before the first page is read", () => {
  onArchiveOf(ARCHIVE_PAGE + 1);
  theFake().hold("archive");
  const { result } = renderArchive();

  act(() => result.current.loadMore());

  expect([shown(result.current), theFake().calls("archive").map((call) => call.args[1]?.offset)]).toEqual([{ loaded: { status: "loading" }, loadingMore: false }, [0]]);
});

it("should fail to read the next page in the factory's words", async () => {
  onArchiveOf(ARCHIVE_PAGE + 1);
  const { result } = renderArchive();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  theFake().refuse("archive", new Error("connection reset"));

  act(() => result.current.loadMore());

  await waitFor(() => expect(shown(result.current)).toEqual({ loaded: { status: "failed", message: "connection reset" }, loadingMore: false }));
});

it("should show the new search, not the next page of the one before", async () => {
  onArchiveOf(ARCHIVE_PAGE + 1);
  const { result, rerender } = renderArchive();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  theFake().hold("archive");
  act(() => result.current.loadMore());

  rerender({ search: "task-01", outcome: undefined, sort: "newest" });
  await act(aMoment);
  // The new search is answered first, the next page of the one before last.
  act(() => theFake().release("archive", "newest-first"));
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  expect(shown(result.current)).toEqual({
    loaded: { status: "loaded", value: { tasks: [archivedTask(1)], counts: { all: 1, merged: 1, closed: 0, cancelled: 0 }, more: false } },
    loadingMore: false,
  });
});

/** The query the hook is rendered with. */
interface Query {
  search: string;
  outcome: ArchiveOutcome | undefined;
  sort: ArchiveSort;
}

/** Starts the test on todo-cli holding `count` merged tasks, `task-01`
 * closed most recently. */
function onArchiveOf(count: number): void {
  const tasks = Array.from({ length: count }, (_, index) => anArchivedFakeTask({ slug: slugOf(index + 1), closed_at: closedAt(index + 1) }));
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

/** The archive of todo-cli read with `query`, which a rerender changes. */
function renderArchive(query: Query = { search: "", outcome: undefined, sort: "newest" }) {
  return renderHook((asked: Query) => useArchive("todo-cli", asked.search, asked.outcome, asked.sort), { initialProps: query, wrapper: withFactory() });
}

/** The first `count` tasks `onArchiveOf` seeds, as the archive lists them. */
function archivedTasks(count: number): ArchivedTask[] {
  return Array.from({ length: count }, (_, index) => archivedTask(index + 1));
}

function archivedTask(nth: number): ArchivedTask {
  const slug = slugOf(nth);
  return { slug, number: 1, title: slug, description: "d", outcome: "merged", pull_request_url: undefined, closed_at: closedAt(nth), cost_usd: 0, agent_seconds: 0 };
}

function slugOf(nth: number): string {
  return `task-${String(nth).padStart(2, "0")}`;
}

/** `nth` hours before the board's days began, six days before the test's. */
function closedAt(nth: number): string {
  return new Date(Date.UTC(2026, 11, 2, 0) - nth * 60 * 60_000).toISOString();
}

/** Lets the calls asked reach the fake, so `release` finds them held. */
function aMoment(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function shown(list: ArchiveList): { loaded: Loaded<unknown>; loadingMore: boolean } {
  return { loaded: list.loaded, loadingMore: list.loadingMore };
}
