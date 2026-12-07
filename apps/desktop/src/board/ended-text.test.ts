import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { doneOutcome } from "./ended-text";

it("should say merged, cancelled or nothing", () => {
  const status = (state: "merged" | "closed") => ({ state, review: "none" as const, up_to_date: true, checks: [] });

  expect([
    doneOutcome(aTask({ phase: "closed", pull_request_status: status("merged") })),
    doneOutcome(aTask({ phase: "cancelled" })),
    doneOutcome(aTask({ phase: "closed", pull_request_status: status("closed") })),
    doneOutcome(aTask({ phase: "closed" })),
  ]).toEqual(["merged", "cancelled", undefined, undefined]);
});
