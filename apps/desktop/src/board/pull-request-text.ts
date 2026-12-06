import type { PullRequestStatus, Task } from "../api/factory";

/** What the factory waits for on a task's pull request. */
export function pullRequestWaitLine(task: Task): string {
  if (task.phase === "merging") {
    return "merges when CI is green";
  }
  switch (task.waiting_for) {
    case "checks":
      return "watching for CI and review comments";
    case "mergeability":
      return "waiting for GitHub to check for conflicts";
    default:
      return "the factory watches the pull request";
  }
}

/** ["✓ 2", "1 running", "1 failed"], zeros left out; [] without a status. */
export function checksSummary(status: PullRequestStatus | null | undefined): readonly string[] {
  if (!status) {
    return [];
  }
  const of = (result: string) => status.checks.filter((check) => check.result === result).length;
  return [
    [of("passed"), (n: number) => `✓ ${n}`],
    [of("pending"), (n: number) => `${n} running`],
    [of("failed"), (n: number) => `${n} failed`],
  ].flatMap(([n, say]) => ((n as number) > 0 ? [(say as (n: number) => string)(n as number)] : []));
}

/** "no review yet" | "approved" | "changes requested"; undefined without a status. */
export function reviewStateText(status: PullRequestStatus | null | undefined): string | undefined {
  switch (status?.review) {
    case "none":
      return "no review yet";
    case "approved":
      return "approved";
    case "changes-requested":
      return "changes requested";
    default:
      return undefined;
  }
}
