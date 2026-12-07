import type { Task } from "../api/factory";
import { useNow } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { costText } from "./cost-text";
import { waited } from "./needs-you";
import { PullRequestButton } from "./PullRequestButton";
import { checksSummary, pullRequestWaitLine, reviewStateText } from "./pull-request-text";
import { TaskTitle } from "./TaskTitle";

/** The tasks in review or merging that the factory watches: no agent slot is used. */
export function PullRequestsSection({ tasks }: { tasks: readonly Task[] }) {
  const now = useNow();
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Pull requests">
      <SectionHeader title="Pull requests" hint="the factory watches CI and reviews · no agent slot used" />
      <ul className="card rows">
        {tasks.map((task) => {
          const status = task.pull_request_status;
          const review = reviewStateText(status);
          return (
            <li key={task.slug} className="row">
              <span className="phase-column">
                <PhaseBadge phase={task.phase} />
              </span>
              <div className="row-main">
                <TaskTitle task={task} />
                <span className="row-line">{pullRequestWaitLine(task)}</span>
              </div>
              {checksSummary(status).map((part) => (
                <span key={part} className={part.startsWith("✓") ? "checks-passed" : part.endsWith("failed") ? "checks-failed" : "checks-running"}>
                  {part}
                </span>
              ))}
              {review !== undefined && <span className={review === "approved" ? "review-approved" : "row-aside"}>{review}</span>}
              <span className="row-cost">{costText(task.cost_usd)}</span>
              <span className="row-pr">
                <PullRequestButton url={task.pull_request_url} size="row" />
              </span>
              <span className="row-time">{waited(task.updated_at, now)}</span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
