import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import type { QueueRow } from "./board-sections";
import { dropLineSide, moveDownPosition, moveUpPosition } from "./queue-moves";

/** This project's rows at places 1, 4 and 5 of a queue that holds other projects' tasks between. */
const rows: QueueRow[] = [1, 4, 5].map((position) => ({
  task: aTask({ slug: `task-${position}` }),
  entry: { project: "todo-cli", task: `task-${position}`, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined },
  position,
}));

it("should move to the previous or next row's place", () => {
  expect([0, 1, 2].map((index) => moveUpPosition(rows, index))).toEqual([undefined, 1, 4]);
  expect([0, 1, 2].map((index) => moveDownPosition(rows, index))).toEqual([4, 5, undefined]);
});

it("should put the drop line before a row above and after a row below", () => {
  expect([dropLineSide(2, 0), dropLineSide(0, 2), dropLineSide(1, 0), dropLineSide(1, 2)]).toEqual(["before", "after", "before", "after"]);
});
