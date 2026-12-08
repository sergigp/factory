import { act, renderHook, waitFor } from "@testing-library/react";
import { expect, it } from "vitest";
import type { ActivityEntry, Factory, HistoryEntry } from "../api/factory";
import type { FakeProject } from "../api/fake-project";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { withFactory } from "../test-support/render-with-factory";
import type { Loaded } from "./loaded";
import { ACTIVITY_PAGE, useActivity, type ActivityFeed } from "./use-activity";

it("should read the project's activity, newest first", async () => {
  const fixes = edits(1, 3, 5);
  const docs = edits(2, 4);
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history: fixes }), aFakeTask({ slug: "write-docs" }, { history: docs })]));
  const { result } = renderActivity();
  const before = shown(result.current);

  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  expect([before, shown(result.current)]).toEqual([
    { loaded: { status: "loading" }, hasEarlier: false },
    {
      loaded: { status: "loaded", value: [activity("fix-typo", fixes[0]), activity("write-docs", docs[0]), activity("fix-typo", fixes[1]), activity("write-docs", docs[1]), activity("fix-typo", fixes[2])] },
      hasEarlier: false,
    },
  ]);
  expect(theFake().calls("activity")).toEqual([{ verb: "activity", args: ["todo-cli", { limit: ACTIVITY_PAGE }] }]);
});

it("should say there is earlier activity if the page read is full", async () => {
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history: edits(...minutes(ACTIVITY_PAGE)) })]));
  const { result } = renderActivity();

  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  expect(result.current.hasEarlier).toEqual(true);
});

it("should add the earlier activity, the entry at the oldest time read again once", async () => {
  const history = edits(...minutes(ACTIVITY_PAGE + 5));
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history })]));
  const { result } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  act(() => result.current.loadEarlier());

  await waitFor(() => expect(shown(result.current)).toEqual({ loaded: { status: "loaded", value: history.map((entry) => activity("fix-typo", entry)) }, hasEarlier: false }));
  expect(theFake().calls("activity").map((call) => call.args[1])).toEqual([
    { limit: ACTIVITY_PAGE },
    { before: new Date(Date.parse(at(ACTIVITY_PAGE)) + 1).toISOString(), limit: ACTIVITY_PAGE },
  ]);
});

it("should offer the earlier activity after a full page the server sent, one entry of it left out, and read on from that page's oldest", async () => {
  const history = edits(...minutes(ACTIVITY_PAGE + 5));
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history })]));
  const { result } = renderActivity(withoutOldestRead(theFake()));
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  const first = shown(result.current);

  act(() => result.current.loadEarlier());

  await waitFor(() => expect(theFake().calls("activity")).toHaveLength(2));
  expect([first, theFake().calls("activity").map((call) => call.args[1])]).toEqual([
    { loaded: { status: "loaded", value: history.slice(0, ACTIVITY_PAGE - 1).map((entry) => activity("fix-typo", entry)) }, hasEarlier: true },
    [{ limit: ACTIVITY_PAGE }, { before: new Date(Date.parse(at(ACTIVITY_PAGE)) + 1).toISOString(), limit: ACTIVITY_PAGE }],
  ]);
});

it("should fail to read the activity in the factory's words", async () => {
  onTheBoard(aFakeProject());
  theFake().refuse("activity", new Error("the factory is not running"));
  const { result } = renderActivity();

  await waitFor(() => expect(shown(result.current)).toEqual({ loaded: { status: "failed", message: "the factory is not running" }, hasEarlier: false }));
});

it("should fail to read the earlier activity in the factory's words", async () => {
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history: edits(...minutes(ACTIVITY_PAGE + 1)) })]));
  const { result } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  theFake().refuse("activity", new Error("connection reset"));

  act(() => result.current.loadEarlier());

  await waitFor(() => expect(shown(result.current)).toEqual({ loaded: { status: "failed", message: "connection reset" }, hasEarlier: false }));
});

it("should skip reading earlier activity if there is none shown", async () => {
  onTheBoard(aFakeProject());
  const { result } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  act(() => result.current.loadEarlier());

  expect(theFake().calls("activity")).toHaveLength(1);
});

it("should read the activity again when the factory changes", async () => {
  const history = edits(2, 3);
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history })]));
  const { result } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  const [newest] = edits(1);

  act(() => theFake().setDetail("todo-cli", "fix-typo", { history: [...history, ...edits(1)] }));

  await waitFor(() =>
    expect(shown(result.current)).toEqual({
      loaded: { status: "loaded", value: [activity("fix-typo", newest), ...history.map((entry) => activity("fix-typo", entry))] },
      hasEarlier: false,
    }),
  );
});

it("should keep the earlier activity read, and whether more is left, when the factory changes", async () => {
  const history = edits(...minutes(ACTIVITY_PAGE + 5).map((minute) => minute + 1));
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history })]));
  const { result } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));
  act(() => result.current.loadEarlier());
  await waitFor(() => expect(theFake().calls("activity")).toHaveLength(2));
  await waitFor(() => expect(result.current.hasEarlier).toEqual(false));
  const newest = edits(1);

  act(() => theFake().setDetail("todo-cli", "fix-typo", { history: [...newest, ...history] }));

  await waitFor(() => expect(theFake().calls("activity")).toHaveLength(3));
  await waitFor(() =>
    expect(shown(result.current)).toEqual({ loaded: { status: "loaded", value: [...newest, ...history].map((entry) => activity("fix-typo", entry)) }, hasEarlier: false }),
  );
});

it("should show loading, not the project before, when asked for another project", async () => {
  const history = edits(1);
  onTheBoard(aFakeProject([aFakeTask({ slug: "fix-typo" }, { history: edits(2) })]), aFakeProject([aFakeTask({ slug: "add-logo" }, { history })], { name: "website" }));
  const { result, rerender } = renderActivity();
  await waitFor(() => expect(result.current.loaded.status).toEqual("loaded"));

  rerender({ project: "website" });
  const switched = shown(result.current);

  await waitFor(() => expect(result.current.loaded).toEqual({ status: "loaded", value: [activity("add-logo", history[0])] }));
  expect(switched).toEqual({ loaded: { status: "loading" }, hasEarlier: false });
});

/** Starts the test on a board of `projects`, at `TEST_NOW`. */
function onTheBoard(...projects: FakeProject[]): void {
  startNewFake({ projects, clock: fakeClock(TEST_NOW) });
}

/** The activity of `project` (todo-cli unless a rerender changes it), read from `factory` (the test's fake unless given). */
function renderActivity(factory: Factory = theFake()) {
  return renderHook(({ project }: { project: string }) => useActivity(project), { initialProps: { project: "todo-cli" }, wrapper: withFactory(factory) });
}

/** `factory`, but each page of activity it reads leaves out its oldest
 * entry, as the app leaves out one of a kind it does not know. */
function withoutOldestRead(factory: Factory): Factory {
  return { ...factory, activity: async (project, page) => factory.activity(project, page).then((read) => ({ ...read, entries: read.entries.slice(0, -1) })) };
}

/** 1, 2, … `count`. */
function minutes(count: number): number[] {
  return Array.from({ length: count }, (_, index) => index + 1);
}

/** An edit of the description in the backlog per minute given, `minute` minutes before now; newest first. */
function edits(...minutesAgo: number[]): HistoryEntry[] {
  return minutesAgo.map((minute) => ({ at: at(minute), event: "edited", from: "backlog", to: "backlog" }));
}

function at(minutesAgo: number): string {
  return new Date(TEST_NOW.getTime() - minutesAgo * 60_000).toISOString();
}

/** A history entry of the task `slug` as the activity says it. */
function activity(slug: string, entry: HistoryEntry | undefined): ActivityEntry {
  if (!entry) {
    throw new Error("no entry");
  }
  return { task: slug, number: undefined, title: undefined, entry: { kind: "history", phase: entry.from, ...entry } };
}

function shown(feed: ActivityFeed): { loaded: Loaded<readonly ActivityEntry[]>; hasEarlier: boolean } {
  return { loaded: feed.loaded, hasEarlier: feed.hasEarlier };
}
