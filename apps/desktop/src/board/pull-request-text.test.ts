import { expect, it } from "vitest";
import type { PullRequestStatus } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { checksSummary, pullRequestWaitLine, reviewStateText } from "./pull-request-text";

const status = (results: PullRequestStatus["checks"][number]["result"][], review: PullRequestStatus["review"] = "none"): PullRequestStatus => ({
  state: "open",
  review,
  up_to_date: true,
  checks: results.map((result, index) => ({ name: `check-${index}`, result })),
});

it("should summarise the checks without zeros", () => {
  expect([
    checksSummary(status(["passed", "passed", "pending"])),
    checksSummary(status(["passed", "failed", "skipped"])),
    checksSummary(status(["pending"])),
    checksSummary(status([])),
    checksSummary(undefined),
    checksSummary(undefined),
  ]).toEqual([["✓ 2", "1 running"], ["✓ 1", "1 failed"], ["1 running"], [], [], []]);
});

it("should say the review state", () => {
  expect([reviewStateText(status([], "none")), reviewStateText(status([], "approved")), reviewStateText(status([], "changes-requested")), reviewStateText(undefined)]).toEqual([
    "no review yet",
    "approved",
    "changes requested",
    undefined,
  ]);
});

it("should say a review state the app does not know as unknown", () => {
  expect(reviewStateText(status([], "unknown"))).toEqual("review unknown");
});

it("should say what the factory waits for", () => {
  expect([
    pullRequestWaitLine(aTask({ phase: "review", waiting_for: "checks" })),
    pullRequestWaitLine(aTask({ phase: "review", waiting_for: "mergeability" })),
    pullRequestWaitLine(aTask({ phase: "review" })),
    pullRequestWaitLine(aTask({ phase: "merging" })),
  ]).toEqual([
    "watching for CI and review comments",
    "waiting for GitHub to check for conflicts",
    "the factory watches the pull request",
    "merges when CI is green",
  ]);
});
