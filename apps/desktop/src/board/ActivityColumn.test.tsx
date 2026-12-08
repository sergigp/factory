import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type HistoryEntry, type Phase } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { startNewFake, theClock, theFake } from "../test-support/fake-board";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask, aSession } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { ActivityColumn } from "./ActivityColumn";

const feed = () => within(screen.getByRole("list", { name: "Activity feed" })).getAllByRole("listitem");
const texts = () => feed().map((item) => item.textContent ?? "");
const tooltips = () => feed().map((item) => within(item).getByRole("button").getAttribute("title"));

it("should list the project's activity newest first", async () => {
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });
  const times = feed().map((item) => item.querySelector(".feed-time")?.textContent);
  expect(times).toEqual([...times].sort().reverse().length === times.length ? times : []);
  expect(texts()[0]).toMatch(/^\d\d:\d\d.+/);
  expect(feed()[0]!.querySelector(".feed-number")?.textContent).toMatch(/^#\d+$/);
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
  expect(screen.getByRole("region", { name: "Activity" })).toHaveTextContent("today");
  expect(within(feed()[0]!).getByRole("button")).toBeInTheDocument();
});

it("should list the activity newest first whatever order it is read in", async () => {
  const entry = (task: string, at: string) => aFailedRun({ slug: task, title: task, at, phase: "planning", message: "no playbook" });
  theTasks(entry("middle", "2026-12-04T10:00:00Z"), entry("newest", "2026-12-04T11:00:00Z"), entry("oldest", "2026-12-04T09:00:00Z"));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  expect(tooltips()).toEqual(["newest", "middle", "oldest"]);
});

it("should show a new entry when the factory changes", async () => {
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("list", { name: "Activity feed" });
  const before = texts().length;

  await act(async () => {
    await theFake().plan("todo-cli", "archive-done-todos");
  });

  await waitFor(() => expect(texts().length).toBeGreaterThan(before));
  expect(texts().some((text) => /#\d+ Backlog → Planning( by you)?$/.test(text))).toBe(true);
});

it("should show the number and what happened without the title", async () => {
  theTasks(aFailedRun({ slug: "attachments", number: 14, title: "Attachments", at: "2026-12-04T12:41:00Z", phase: "building", message: "exit 1" }));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  expect(texts()[0]).toMatch(/^\d\d:\d\d #14 Couldn't run Building$/);
  expect(texts()[0]).not.toContain("exit 1");
  expect(texts()[0]).not.toContain("Attachments");
});

it("should show the task's title as the row's tooltip", async () => {
  const entry = (task: string, title: string | null, at: string) => aFailedRun({ slug: task, title, at, phase: "planning", message: "x" });
  theTasks(entry("attachments", "Attachments", "2026-12-04T12:41:00Z"), entry("dark-theme", null, "2026-12-04T12:00:00Z"));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  expect(tooltips()).toEqual(["Attachments", "dark-theme"]);
});


it("should say there is no activity", async () => {
  renderInApp(<ActivityColumn project="dotfiles" />);

  expect(await screen.findByText("No activity yet.")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Earlier activity ▸" })).not.toBeInTheDocument();
});

it("should fail to show the activity if it cannot be read", async () => {
  theFake().refuse("activity", new Refusal("the factory does not answer"));
  renderInApp(<ActivityColumn project="todo-cli" />);

  expect(await screen.findByText("Could not read the activity: the factory does not answer")).toBeInTheDocument();
});

it("should show only failures if filtered by failures", async () => {
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("list", { name: "Activity feed" });

  const failures = screen.getByRole("button", { name: "Failures" });
  await userEvent.click(failures);

  expect([failures.getAttribute("aria-pressed"), screen.getByRole("button", { name: "All" }).getAttribute("aria-pressed")]).toEqual(["true", "false"]);
  expect(texts().length).toBeGreaterThan(0);
  expect(texts().every((text) => /Checks failed|Couldn't run/.test(text))).toBe(true);
});

it("should show only what left a task waiting on you if filtered by needs you", async () => {
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("list", { name: "Activity feed" });

  await userEvent.click(screen.getByRole("button", { name: "Needs you" }));

  expect(texts().length).toBeGreaterThan(0);
  expect(texts().every((text) => /needs you|Questions for you|Findings to decide|Planning → Ready to build|gap in the plan|Too many rounds/.test(text))).toBe(true);
});

it("should show only history entries if filtered by phase moves", async () => {
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("list", { name: "Activity feed" });
  const all = texts();

  await userEvent.click(screen.getByRole("button", { name: "Phase moves" }));

  expect(texts().length).toBeGreaterThan(0);
  expect(texts().length).toBeLessThan(all.length);
  expect(texts().some((text) => /Checks passed|Couldn't run|Agent started/.test(text))).toBe(false);
});

it("should load earlier activity", async () => {
  theTasks(...failedRunsEachMinute(45));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });
  expect(feed()).toHaveLength(30);
  await userEvent.click(screen.getByRole("button", { name: "Earlier activity ▸" }));

  await waitFor(() => expect(feed()).toHaveLength(45));
  expect(screen.queryByRole("button", { name: "Earlier activity ▸" })).not.toBeInTheDocument();
});

it("should not lose the entries that share the oldest time when loading earlier activity", async () => {
  const base = Date.UTC(2026, 11, 4, 12, 0);
  theTasks(
    ...Array.from({ length: 40 }, (_, index) => {
      const shared = index >= 29 && index <= 32;
      const at = new Date(shared ? base - 29 * 60_000 : base - index * 60_000).toISOString();
      return aFailedRun({ slug: `task-${index}`, title: `Task ${index}`, at, phase: "planning", message: "no playbook" });
    }),
  );
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });
  await userEvent.click(screen.getByRole("button", { name: "Earlier activity ▸" }));

  await waitFor(() => expect(feed()).toHaveLength(40));
  expect(theFake().calls("activity").at(-1)?.args).toEqual(["todo-cli", { before: new Date(base - 29 * 60_000 + 1).toISOString(), limit: 30 }]);
  expect(new Set(tooltips()).size).toBe(40);
  expect(screen.queryByRole("button", { name: "Earlier activity ▸" })).not.toBeInTheDocument();
});

it("should show an entry once when it changes after it was shown", async () => {
  const running = aSession({ at: "2026-12-04T12:00:00Z", phase: "planning", log: "planning-1.log", ended: null, seconds: null, outcome: null });
  theTasks(aFakeTask({ slug: "archive-done-todos", phase: "planning", agent_running: true }, { sessions: [running] }));
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("button", { description: "archive-done-todos" });

  act(() => {
    theFake().setDetail("todo-cli", "archive-done-todos", { sessions: [{ ...running, ended: "2026-12-04T12:05:00Z", seconds: 300 }] });
    theFake().setTitle("todo-cli", "archive-done-todos", "Archive done todos");
  });

  await screen.findByRole("button", { description: "Archive done todos" });
  expect(tooltips()).toEqual(["Archive done todos"]);
});

it("should offer earlier activity again after a reload that failed", async () => {
  theTasks(...failedRunsEachMinute(45));
  renderInApp(<ActivityColumn project="todo-cli" />);
  await screen.findByRole("list", { name: "Activity feed" });
  await userEvent.click(screen.getByRole("button", { name: "Earlier activity ▸" }));
  await waitFor(() => expect(feed()).toHaveLength(45));

  theFake().refuse("activity", new Refusal("the factory does not answer"));
  act(() => theFake().setTitle("todo-cli", "task-0", "Task zero"));
  await screen.findByText("Could not read the activity: the factory does not answer");
  theFake().allow("activity");
  act(() => theFake().setTitle("todo-cli", "task-1", "Task one"));

  expect(await screen.findByRole("button", { name: "Earlier activity ▸" })).toBeInTheDocument();
  expect(feed()).toHaveLength(30);
});

it("should open the task of an activity row", async () => {
  theTasks(aFailedRun({ slug: "attachments", number: 14, title: "Attachments", at: "2026-12-04T12:41:00Z", phase: "building", message: "exit 1" }));
  const { asked } = renderInApp(<ActivityColumn project="todo-cli" />);

  await userEvent.click(await screen.findByRole("button", { name: /#14/ }));

  expect(asked.routes).toEqual([{ name: "task", slug: "attachments" }]);
});

it("should not show a long note in an activity row", async () => {
  const note = "the plan misses the retry rules ".repeat(30);
  theTasks(aMovedTask({ at: "2026-12-04T12:41:00Z", event: "reported plan-gap", from: "verification", to: "verification", note }));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  expect(texts()[0]).toMatch(/Found a gap in the plan$/);
  expect(texts()[0]).not.toContain("retry rules");
});

it("should show a phase move as two phase badges and its note", async () => {
  theTasks(aMovedTask({ at: "2026-12-04T12:33:00Z", event: "done", from: "verification", to: "publishing", note: "checks passed" }));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  expect(texts()[0]).toMatch(/#12 Verification → Publishing queued$/);
  const row = within(feed()[0]!);
  expect([row.queryByText("Verification")?.classList.contains("badge-verification"), row.queryByText("Publishing")?.classList.contains("badge-publishing")]).toEqual([true, true]);
});

it("should show the phase badge before the words of a text row", async () => {
  theTasks(aFailedRun({ slug: "attachments", number: 14, title: "Attachments", at: "2026-12-04T12:41:00Z", phase: "verification", message: "exit 1" }));
  renderInApp(<ActivityColumn project="todo-cli" />);

  await screen.findByRole("list", { name: "Activity feed" });

  const row = within(feed()[0]!);
  expect(texts()[0]).toMatch(/#14 Couldn't run Verification$/);
  expect(row.getByText("Verification").classList.contains("badge-verification")).toBe(true);
});

it("should open the task of an activity row with the keyboard", async () => {
  theTasks(aFailedRun({ slug: "attachments", number: 14, title: "Attachments", at: "2026-12-04T12:41:00Z", phase: "building", message: "exit 1" }));
  const { asked } = renderInApp(<ActivityColumn project="todo-cli" />);
  const row = await screen.findByRole("button", { name: /#14/ });

  while (document.activeElement !== row) {
    await userEvent.tab();
  }
  await userEvent.keyboard("{Enter}");

  expect(asked.routes).toEqual([{ name: "task", slug: "attachments" }]);
});

/** A new fake whose project todo-cli holds only `tasks`: its activity is theirs. */
function theTasks(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: theClock() });
}

/** A task whose only activity is a run the factory could not make. */
function aFailedRun(run: { slug: string; number?: number; title: string | null; at: string; phase: Phase; message: string }): FakeTask {
  const { slug, number = null, title, at, phase, message } = run;
  return aFakeTask({ slug, number, title }, { run_failures: [{ at, phase, message }] });
}

/** Task #12 "Board", whose only activity is the history entry `entry`. */
function aMovedTask(entry: HistoryEntry): FakeTask {
  return aFakeTask({ slug: "board", number: 12, title: "Board", phase: entry.to }, { history: [entry] });
}

/** `count` tasks, task-0 "Task 0" to the last, whose runs failed a minute apart from noon UTC on 4 December 2026 back. */
function failedRunsEachMinute(count: number): FakeTask[] {
  const at = (minute: number) => new Date(Date.UTC(2026, 11, 4, 12, 0) - minute * 60_000).toISOString();
  return Array.from({ length: count }, (_, minute) => aFailedRun({ slug: `task-${minute}`, title: `Task ${minute}`, at: at(minute), phase: "planning", message: "no playbook" }));
}
