import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { buildProgress, buildProgressText, runningProgress } from "./running-progress";

it("should say the plan task in hand, capped at the total", () => {
  const building = (done: number, total: number) => runningProgress(aTask({ phase: "building", plan_progress: { done, total } }));

  expect([building(0, 10), building(5, 10), building(10, 10)]).toEqual(["plan task 1 of 10", "plan task 6 of 10", "plan task 10 of 10"]);
});

it("should say the round without plan progress", () => {
  expect([
    runningProgress(aTask({ phase: "planning", failed_gates: 0 })),
    runningProgress(aTask({ phase: "building", plan_progress: undefined, failed_gates: 2 })),
    runningProgress(aTask({ phase: "verification", plan_progress: { done: 1, total: 2 } })),
  ]).toEqual(["round 1", "round 3", "round 1"]);
});

it("should give the plan progress only while building", () => {
  expect([
    buildProgress(aTask({ phase: "building", plan_progress: { done: 5, total: 10 } })),
    buildProgress(aTask({ phase: "building", plan_progress: undefined })),
    buildProgress(aTask({ phase: "verification", plan_progress: { done: 1, total: 2 } })),
    buildProgress(aTask({ phase: "planning" })),
  ]).toEqual([{ done: 5, total: 10 }, undefined, undefined, undefined]);
});

it("should write the task count", () => {
  expect([
    buildProgressText({ done: 0, total: 4 }),
    buildProgressText({ done: 5, total: 10 }),
    buildProgressText({ done: 10, total: 10 }),
  ]).toEqual(["0/4 tasks", "5/10 tasks", "10/10 tasks"]);
});
