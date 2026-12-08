import type { PullRequestStatus, Task } from "../api/factory";

/** What the factory waits for on a task's pull request. */
export function pullRequestWaitLine(task: Task): string {
  if (task.phase === "merging") {
    return "merges when CI is green";
  }
  const waitingFor = task.waiting_for;
  switch (waitingFor) {
    case "checks":
      return "watching for CI and review comments";
    case "mergeability":
      return "waiting for GitHub to check for conflicts";
    case "approval":
    case undefined:
      return "the factory watches the pull request";
    default: {
      const unknown: never = waitingFor;
      return unknown;
    }
  }
}

/** ["✓ 2", "1 running", "1 failed"], zeros left out; [] without a status. */
export function checksSummary(status: PullRequestStatus | undefined): readonly string[] {
  if (!status) {
    return [];
  }
  const of = (result: string) => status.checks.filter((check) => check.result === result).length;
  return [
    { n: of("passed"), say: (n: number) => `✓ ${n}` },
    { n: of("pending"), say: (n: number) => `${n} running` },
    { n: of("failed"), say: (n: number) => `${n} failed` },
  ].flatMap(({ n, say }) => (n > 0 ? [say(n)] : []));
}

/** "no review yet" | "approved" | "changes requested" | "review unknown"; undefined without a status. */
export function reviewStateText(status: PullRequestStatus | undefined): string | undefined {
  switch (status?.review) {
    case "none":
      return "no review yet";
    case "approved":
      return "approved";
    case "changes-requested":
      return "changes requested";
    case "unknown":
      return "review unknown";
    case undefined:
      return undefined;
  }
}
