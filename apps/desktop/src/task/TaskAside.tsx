import { useState } from "react";
import { Refusal, type Readiness, type RouteKind, type Task, type TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { copyOfTask } from "../app/moves";
import { clock, fullTime, useNow } from "../app/time";
import { needOf } from "../board/need";
import type { QueueEntry } from "../board/queue-entry";
import { taskHeading } from "../board/task-heading";
import { PhaseBadge } from "../ui/PhaseBadge";
import { PhaseMove } from "../ui/PhaseMove";
import { TextLink } from "../ui/TextLink";
import { isFailed, shortText, type ActivityItem } from "./activity";
import { endEntry, isMerged } from "./closed-card-text";
import { OpenWorktree } from "./OpenWorktree";
import { PhasesSection } from "./PhasesSection";
import { PullRequestCard } from "./PullRequestCard";
import { RouteSection } from "./RouteSection";
import { asideStatus } from "./state-card-text";
import type { TaskDocument } from "./task-documents";
import { dollars, phaseUsage } from "./usage";

/** How many of the latest activity entries the side lists. */
const LATEST = 4;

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
      <Actions detail={detail} />
    </aside>
  );
}

/** The route, the worktree, a copy, and the one way to end or drop the task. None of the moves
 * for a task in a phase the app does not know: it cannot tell which the factory takes. */
function Actions({ detail }: { detail: TaskDetail }) {
  const app = useApp();
  const factory = useFactory();
  const { task } = detail;
  const readOnly = task.archived === true || task.phase === "unknown";
  const ended = task.phase === "closed" || task.phase === "cancelled";
  const backlog = task.phase === "backlog";

  const remove = async () => {
    if (await app.act(() => factory.remove(app.project, task.slug))) {
      app.go({ name: "board" });
    }
  };
  const copy = async () => {
    const copied = await copyOfTask(factory, app.project, detail);
    if (copied.missed) {
      app.notify("Not every image could be copied.");
    }
    app.show({ name: "new-task", copy: { description: copied.description, images: copied.images } });
  };

  return (
    <section className="field aside-actions" aria-label="Actions">
      <h2 className="label">Actions</h2>
      {!backlog && <Routing task={task} readOnly={readOnly} />}
      <OpenWorktree task={task} />
      {task.phase === "cancelled" && (
        <div className="actions">
          <button type="button" className="button compact" onClick={() => void copy()}>
            Copy into a new task
          </button>
        </div>
      )}
      {!readOnly && (backlog || ended) && (
        <TextLink tone="danger" onClick={() => void remove()}>
          {backlog ? "Delete task" : "Remove record"}
        </TextLink>
      )}
      {!readOnly && !backlog && !ended && (
        <TextLink tone="danger" onClick={() => app.show({ name: "cancel", slug: task.slug })}>
          Cancel task
        </TextLink>
      )}
    </section>
  );
}

/** The route of the task, and the move that switches it. A route the
 * factory keeps human is an answer, said in passing, not an error. */
function Routing({ task, readOnly }: { task: Task; readOnly: boolean }) {
  const app = useApp();
  const factory = useFactory();
  const [busy, setBusy] = useState(false);

  const setRoute = async (kind: RouteKind) => {
    setBusy(true);
    try {
      await factory.setRoute(app.project, task.slug, kind);
    } catch (error) {
      if (error instanceof Refusal && error.code === "human-route-required") {
        app.notify(error.message);
      } else {
        await app.act(() => {
          throw error;
        });
      }
    } finally {
      setBusy(false);
    }
  };

  return <RouteSection task={task} onSetRoute={(kind) => void setRoute(kind)} busy={busy} readOnly={readOnly} />;
}
