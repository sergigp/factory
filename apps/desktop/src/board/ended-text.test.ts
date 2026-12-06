import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { endedText } from "./ended-text";

it("should say how a task ended", () => {
  expect([
    endedText(aTask({ phase: "closed", pull_request_url: "https://github.com/o/r/pull/41" })),
    endedText(aTask({ phase: "closed" })),
    endedText(aTask({ phase: "cancelled", pull_request_url: "https://github.com/o/r/pull/41" })),
  ]).toEqual(["✓ merged · PR #41", "✓ closed", "✕ cancelled"]);
});
