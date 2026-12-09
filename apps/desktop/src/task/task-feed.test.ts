import { expect, it } from "vitest";
import type { TimelineEntry } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { feedTitle, taskFeed } from "./task-feed";

const AT = "2026-12-09T10:00:00.000Z";

it("should put the task's timeline newest first, as the board's feed reads it", () => {
  const timeline: TimelineEntry[] = [
    { kind: "history", at: AT, phase: "backlog", event: "created", from: "backlog", to: "backlog" },
    { kind: "run-failed", at: "2026-12-09T11:00:00.000Z", phase: "building", message: "exit 1" },
  ];

  expect(taskFeed(aTask({ slug: "a-task", number: 7, title: "A task" }), timeline)).toEqual([
    { task: "a-task", number: 7, title: "A task", entry: timeline[1] },
    { task: "a-task", number: 7, title: "A task", entry: timeline[0] },
  ]);
});

it("should keep for the tooltip what a row leaves out", () => {
  const title = (entry: TimelineEntry) => feedTitle({ task: "a-task", entry });

  expect([
    title({ kind: "history", at: AT, phase: "building", event: "merged", from: "merging", to: "closed", note: "squash" }),
    title({ kind: "session", at: AT, phase: "building", log: "b.log", ended: "exited with status 1" }),
    title({ kind: "run-failed", at: AT, phase: "building", message: "no worktree" }),
    title({ kind: "gate", at: AT, phase: "building", passed: false, checks: [{ name: "lint", passed: false, detail: "" }, { name: "test", passed: true, detail: "" }] }),
    title({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }),
  ]).toEqual(["squash", "exited with status 1", "no worktree", "Failed: lint", undefined]);
});
