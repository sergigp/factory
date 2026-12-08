import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { runningProgress } from "./running-progress";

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
