import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openOutside } from "../app/open-outside";
import { useNow } from "../app/time";
import { messageOf } from "../app/useBoard";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { pullRequestNumber, waited } from "./needs-you";
import { checksSummary, pullRequestWaitLine, reviewStateText } from "./pull-request-text";
import { TaskTitle } from "./TaskTitle";

/** The tasks in review or merging that the factory watches: no agent slot is used. */
export function PullRequestsSection({ tasks }: { tasks: readonly Task[] }) {
  const now = useNow();
  const app = useApp();
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Pull requests">
      <SectionHeader title="Pull requests" hint="the factory watches CI and reviews · no agent slot used" />
      <ul className="card rows">
        {tasks.map((task) => {
          const status = task.pull_request_status;
          const number = pullRequestNumber(task.pull_request_url);
          const review = reviewStateText(status);
          return (
            <li key={task.slug} className="row">
              <PhaseBadge phase={task.phase} />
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
              {task.pull_request_url && (
                <button
                  type="button"
                  className="link-button"
                  onClick={() => openOutside(task.pull_request_url ?? "").catch((error) => app.notify(messageOf(error)))}
                >
                  {number ? `#${number} ↗` : "PR ↗"}
                </button>
              )}
              <span className="row-time">{waited(task.updated_at, now)}</span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
