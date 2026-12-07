import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { timeOfDay } from "../app/time";
import { doneOutcome, doneText } from "./ended-text";

it("should say merged, cancelled or nothing", () => {
  const status = (state: "merged" | "closed") => ({ state, review: "none" as const, up_to_date: true, checks: [] });

  expect([
    doneOutcome(aTask({ phase: "closed", pull_request_status: status("merged") })),
    doneOutcome(aTask({ phase: "cancelled" })),
    doneOutcome(aTask({ phase: "closed", pull_request_status: status("closed") })),
    doneOutcome(aTask({ phase: "closed" })),
  ]).toEqual(["merged", "cancelled", undefined, undefined]);
});

it("should say how and when a task done today ended", () => {
  const at = "2026-12-07T15:30:00Z";
  const merged = { state: "merged" as const, review: "none" as const, up_to_date: true, checks: [] };

  expect([
    doneText(aTask({ phase: "closed", updated_at: at, pull_request_status: merged })),
    doneText(aTask({ phase: "cancelled", updated_at: at })),
    doneText(aTask({ phase: "closed", updated_at: at })),
  ]).toEqual([
    { outcome: "merged", text: `✓ Merged at ${timeOfDay(at)}` },
    { outcome: "cancelled", text: `✕ Cancelled at ${timeOfDay(at)}` },
    { outcome: undefined, text: `Closed at ${timeOfDay(at)}` },
  ]);
});
