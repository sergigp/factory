import { expect, it } from "vitest";
import type { PullRequestStatus } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { pullRequestFacts } from "./pull-request-facts";

const STATUS: PullRequestStatus = {
  state: "open",
  review: "none",
  up_to_date: true,
  checks: [
    { name: "tests", result: "passed" },
    { name: "ci green", result: "failed" },
    { name: "lint", result: "pending" },
  ],
};

it("should mark each check", () => {
  expect(pullRequestFacts(aTask({ pull_request_url: "https://github.com/a/b/pull/48", pull_request_status: STATUS }))?.checks).toEqual(["✓ tests", "✕ ci green", "○ lint"]);
});

it("should say the review and the branch", () => {
  const url = "https://github.com/a/b/pull/48";

  expect([pullRequestFacts(aTask({ pull_request_url: url, pull_request_status: { ...STATUS, checks: [] } })), pullRequestFacts(aTask({ pull_request_url: url })), pullRequestFacts(aTask())]).toEqual([
    { number: "#48", state: "Open", checks: [], review: "No review yet", branch: "branch up to date" },
    { number: "#48", state: undefined, checks: [], review: undefined, branch: undefined },
    undefined,
  ]);
});

it("should say a state, a review and a check result the app does not know as unknown", () => {
  const status: PullRequestStatus = { state: "unknown", review: "unknown", up_to_date: false, checks: [{ name: "lint", result: "unknown" }] };

  expect(pullRequestFacts(aTask({ pull_request_url: "https://github.com/a/b/pull/48", pull_request_status: status }))).toEqual({
    number: "#48",
    state: "Unknown",
    checks: ["? lint"],
    review: "Review unknown",
    branch: "branch behind its base",
  });
});
