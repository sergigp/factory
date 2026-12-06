import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { endedText } from "./ended-text";

const merged = { state: "merged" as const, review: "approved" as const, up_to_date: true, checks: [] };

it("should say how a task ended", () => {
  expect([
    endedText(aTask({ phase: "closed", pull_request_url: "https://github.com/o/r/pull/41", pull_request_status: merged })),
    endedText(aTask({ phase: "closed" })),
    endedText(aTask({ phase: "cancelled", pull_request_url: "https://github.com/o/r/pull/41" })),
  ]).toEqual(["✓ merged · PR #41", "✓ closed", "✕ cancelled"]);
});

it("should say merged only when the pull request state is merged", () => {
  const url = "https://github.com/o/r/pull/41";
  const status = (state: "open" | "merged" | "closed") => ({ ...merged, state });

  expect([
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: status("merged") })),
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: status("closed") })),
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: null })),
    endedText(aTask({ phase: "closed", pull_request_url: url })),
  ]).toEqual(["✓ merged · PR #41", "✓ closed · PR #41", "✓ closed · PR #41", "✓ closed · PR #41"]);
});
