import { pullRequestNumber } from "../board/needs-you";
import type { CheckResult, PullRequestStatus, Task } from "../api/factory";

export interface PullRequestFacts {
  readonly number: string | undefined;
  /** "Open" | "Merged" | "Closed" | "Unknown"; undefined without a status. */
  readonly state: string | undefined;
  /** "✓ tests", "✕ ci green", "○ lint". */
  readonly checks: readonly string[];
  readonly review: string | undefined;
  /** "branch up to date" | "branch behind its base" | undefined. */
  readonly branch: string | undefined;
}

const STATES: Record<PullRequestStatus["state"], string> = { open: "Open", merged: "Merged", closed: "Closed", unknown: "Unknown" };
const REVIEWS: Record<PullRequestStatus["review"], string> = {
  none: "No review yet",
  approved: "Approved",
  "changes-requested": "Changes requested",
  unknown: "Review unknown",
};
const MARKS: Record<CheckResult, string> = { passed: "✓", failed: "✕", pending: "○", skipped: "○", unknown: "?" };

/** Undefined without a pull request. */
export function pullRequestFacts(task: Task): PullRequestFacts | undefined {
  if (task.pull_request_url === undefined) {
    return undefined;
  }
  const status = task.pull_request_status;
  return {
    number: numberOf(task.pull_request_url),
    state: status ? STATES[status.state] : undefined,
    checks: status?.checks.map((check) => `${MARKS[check.result]} ${check.name}`) ?? [],
    review: status ? REVIEWS[status.review] : undefined,
    branch: status ? (status.up_to_date ? "branch up to date" : "branch behind its base") : undefined,
  };
}

/** "#48" from the pull request's URL; undefined when it names no number. */
export function numberOf(url: string): string | undefined {
  const number = pullRequestNumber(url);
  return number === undefined ? undefined : `#${number}`;
}
