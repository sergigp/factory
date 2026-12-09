import type { Readiness, TaskDetail } from "../api/factory";
import { clock, fullTime, useNow } from "../app/time";
import { needOf } from "../board/need";
import type { QueueEntry } from "../board/queue-entry";
import { taskHeading } from "../board/task-heading";
import { PhaseBadge } from "../ui/PhaseBadge";
import { PhaseMove } from "../ui/PhaseMove";
import { TextLink } from "../ui/TextLink";
import { isFailed, shortText, type ActivityItem } from "./activity";
import { endEntry, isMerged } from "./closed-card-text";
import { PhasesSection } from "./PhasesSection";
import { PullRequestCard } from "./PullRequestCard";
import { TaskActions } from "./TaskActions";
import { asideStatus } from "./state-card-text";
import type { TaskDocument } from "./task-documents";
import { dollars, phaseUsage } from "./usage";

/** How many of the latest activity entries the side lists. */
const LATEST = 10;

/** Beside a task: its facts, and at the bottom what can be done with the task itself. */
export function TaskAside({
  detail,
  readiness,
  queued,
  activity,
  onShowDocument,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry;
  activity: readonly ActivityItem[];
  onShowDocument: (document: TaskDocument) => void;
}) {
  const now = useNow();
  const { task, history } = detail;
  const created = history.find((entry) => entry.event === "created")?.at;
  const ending = endEntry(history, task.phase);
  const ended = task.phase === "closed" || task.phase === "cancelled";
  /** An ended task is dated by the move that ended it, not by what was written to it since. */
  const dated = ending ? { ...task, updated_at: ending.at } : task;
  const status = asideStatus(dated, needOf(task, readiness, queued), created, now, readiness, queued, isMerged(detail));
  const rows = phaseUsage(detail.sessions);
  const total = rows[rows.length - 1];

  return (
    <aside className="split-aside">
      <div className="field">
        {task.number !== undefined && <p className="muted">#{task.number}</p>}
        <h1 title={task.description}>{taskHeading(task)}</h1>
        <p className="aside-status">
          <PhaseBadge phase={task.phase} />
          <span className={`small tone-${status.tone}`}>{status.text}</span>
        </p>
      </div>
      {!ended && <PullRequestCard task={task} />}
      <PhasesSection history={history} current={task.phase} />
      {total && (
        <section className="field">
          <h2 className="label">Cost</h2>
          <p>
            <span className="strong">{`${dollars(total.costUsd)}${total.withoutCost > 0 ? "+" : ""}`}</span> <span className="muted">{ended ? "total" : "so far"}</span>
          </p>
          <TextLink onClick={() => onShowDocument("usage")}>Detail ▸</TextLink>
        </section>
      )}
      {activity.length > 0 && (
        <section className="field">
          <h2 className="label">Activity</h2>
          <ol className="history" aria-label="Latest activity">
            {activity.slice(0, LATEST).map((item, index) => (
              <li key={`${item.at}-${index}`}>
                <span className="when muted" title={fullTime(item.at)}>
                  {clock(item.at, now)}
                </span>
                {item.kind === "history" && item.move ? (
                  <PhaseMove from={item.move.from} to={item.move.to} />
                ) : (
                  <span className={isFailed(item) ? "tone-danger" : undefined}>{shortText(item, now)}</span>
                )}
              </li>
            ))}
          </ol>
          <TextLink onClick={() => onShowDocument("activity")}>All activity ▸</TextLink>
        </section>
      )}
      <TaskActions task={task} />
    </aside>
  );
}
