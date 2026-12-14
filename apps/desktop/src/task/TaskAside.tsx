import type { ActivityEntry, Readiness, TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { ActivityFeed } from "../board/ActivityFeed";
import { needOf } from "../board/need";
import type { QueueEntry } from "../board/queue-entry";
import { taskHeading } from "../board/task-heading";
import { PhaseBadge } from "../ui/PhaseBadge";
import { TextLink } from "../ui/TextLink";
import { PhasesSection } from "./PhasesSection";
import { PullRequestCard } from "./PullRequestCard";
import { TaskActions } from "./TaskActions";
import { asideStatus } from "./state-card-text";
import type { TaskDocument } from "./task-documents";
import { feedTitle } from "./task-feed";

/** How many of the latest activity entries the side lists. */
const LATEST = 10;

/** Beside a task: its facts, and at the bottom what can be done with the task itself. */
export function TaskAside({
  detail,
  readiness,
  queued,
  feed,
  onShowDocument,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry;
  /** The task's activity, newest first. */
  feed: readonly ActivityEntry[];
  onShowDocument: (document: TaskDocument) => void;
}) {
  const app = useApp();
  const now = useNow();
  const { task, history } = detail;
  const created = history.find((entry) => entry.event === "created")?.at;
  const ended = task.phase === "closed" || task.phase === "cancelled";
  /** An ended task says how it ended in the card on top, not here. */
  const status = ended ? undefined : asideStatus(task, needOf(task, readiness, queued), created, now, readiness, queued);

  return (
    <aside className="split-aside">
      <div className="field">
        {task.number !== undefined && <p className="muted">#{task.number}</p>}
        <h1 title={task.description}>{taskHeading(task)}</h1>
        <p className="aside-status">
          <PhaseBadge phase={task.phase} />
          {status && <span className={`small tone-${status.tone}`}>{status.text}</span>}
        </p>
        {task.auto_build && (task.phase === "backlog" || task.phase === "planning") && (
          <p className="small muted">Auto build · builds once the plan is ready, without your approval</p>
        )}
      </div>
      {!ended && <PullRequestCard task={task} />}
      <PhasesSection history={history} current={task.phase} />
      {feed.length > 0 && (
        <section className="field">
          <h2 className="label">Activity</h2>
          <ActivityFeed
            entries={feed.slice(0, LATEST)}
            titleOf={feedTitle}
            onOpen={({ entry }) => (entry.kind === "session" ? () => app.show({ name: "log", slug: task.slug, log: entry.log }) : undefined)}
          />
          <TextLink onClick={() => onShowDocument("activity")}>All activity ▸</TextLink>
        </section>
      )}
      <TaskActions task={task} />
    </aside>
  );
}
