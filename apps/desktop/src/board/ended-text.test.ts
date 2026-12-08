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
  const now = new Date(at);
  const merged = { state: "merged" as const, review: "none" as const, up_to_date: true, checks: [] };

  expect([
    doneText(aTask({ phase: "closed", updated_at: at, pull_request_status: merged }), now),
    doneText(aTask({ phase: "cancelled", updated_at: at }), now),
    doneText(aTask({ phase: "closed", updated_at: at }), now),
  ]).toEqual([
    { outcome: "merged", text: `✓ Merged at ${timeOfDay(at)}` },
    { outcome: "cancelled", text: `✕ Cancelled at ${timeOfDay(at)}` },
    { outcome: undefined, text: `Closed at ${timeOfDay(at)}` },
  ]);
});

it("should say the day a task done before today ended", () => {
  const merged = { state: "merged" as const, review: "none" as const, up_to_date: true, checks: [] };
  const yesterday = new Date(2026, 11, 7, 15, 30).toISOString();
  const twoDaysAgo = new Date(2026, 11, 6, 9, 5).toISOString();
  const now = new Date(2026, 11, 8, 12, 0);

  expect([
    doneText(aTask({ phase: "closed", updated_at: yesterday, pull_request_status: merged }), now).text,
    doneText(aTask({ phase: "cancelled", updated_at: twoDaysAgo }), now).text,
  ]).toEqual(["✓ Merged yesterday at 15:30", "✕ Cancelled on Dec 6th at 09:05"]);
});
