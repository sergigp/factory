import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { endedText } from "./ended-text";

const merged = { state: "merged" as const, review: "approved" as const, up_to_date: true, checks: [] };
const url = "https://github.com/o/r/pull/41";

it("should say merged only when the pull request state is merged", () => {
  const status = (state: "open" | "merged" | "closed") => ({ ...merged, state });

  expect([
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: status("merged") })),
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: status("closed") })),
    endedText(aTask({ phase: "closed", pull_request_url: url, pull_request_status: null })),
    endedText(aTask({ phase: "closed", pull_request_url: url })),
  ]).toEqual(["merged", undefined, undefined, undefined]);
});

it("should say nothing of a cancelled task", () => {
  expect(endedText(aTask({ phase: "cancelled", pull_request_url: url, pull_request_status: merged }))).toBeUndefined();
});
