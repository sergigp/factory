import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { taskActions } from "./task-actions";

it("should offer vs code and cancel on a live task with a worktree", () => {
  const phases = ["planning", "ready-to-build", "building", "review"] as const;

  expect(phases.map((phase) => taskActions(aTask({ phase, worktree: "/w" })))).toEqual(phases.map(() => ["open-in-vs-code", "cancel"]));
});

it("should offer cancel alone without a worktree", () => {
  expect(taskActions(aTask({ phase: "planning" }))).toEqual(["cancel"]);
});

it("should offer delete alone in the backlog", () => {
  expect(taskActions(aTask({ phase: "backlog" }))).toEqual(["delete"]);
});

it("should offer nothing on an ended, archived or unknown task", () => {
  const tasks = [aTask({ phase: "closed" }), aTask({ phase: "cancelled" }), aTask({ phase: "unknown" }), aTask({ phase: "building", archived: true })];

  expect(tasks.map(taskActions)).toEqual(tasks.map(() => []));
});
