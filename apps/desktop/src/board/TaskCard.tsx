import { useState } from "react";
import { factory } from "../api/current-factory";
import { Refusal, type Phase, type PlanProgress, type Readiness, type Task } from "../api/factory";
import { routeName } from "../task/route-text";
import { useApp } from "../app/app-context";
import { startPlanning } from "../app/moves";
import { openOutside } from "../app/open-outside";
import { ago, useNow } from "../app/time";
import { messageOf } from "../app/useBoard";
import { LiveTail } from "./LiveTail";
import { buildProgressText, endedLabel, isTitlePending, needOf, needWaitsOnYou, statusOf, taskHeading, type QueueEntry } from "./task-text";

/** A task on the board: what it is and where it stands. A task that waits
 * on the human has its move in the strip above, not here. `queued` is its
 * place in the scheduler's queue, if it waits in it. */
export function TaskCard({ task, readiness, queued = null }: { task: Task; readiness: Readiness; queued?: QueueEntry | null }) {
  const app = useApp();
  const now = useNow();
  const need = needOf(task, readiness, queued);
  const status = statusOf(task, readiness, now, queued);
  const waiting = needWaitsOnYou(need);
  const ended = endedLabel(task);
  const cancelled = task.phase === "cancelled";
  const title = (
    <button type="button" className="card-title" title={task.description} onClick={() => app.go({ name: "task", slug: task.slug })}>
      {taskHeading(task)}
    </button>
  );

  if (isTitlePending(task)) {
    return <TitlePendingCard />;
  }
  return (
    <article className={`card${waiting ? " card-human" : ""}${ended !== undefined ? " card-quiet" : ""}${cancelled ? " card-cancelled" : ""}`}>
      {cancelled ? (
        <div className="card-head">
          {title}
          <span className="tag">Cancelled</span>
        </div>
      ) : (
        title
      )}
      {ended !== undefined ? (
        <p className="small muted">{ended}</p>
      ) : (
        <>
          {need === "start" ? (
            <p className="small muted">Added {ago(task.updated_at, now)}</p>
          ) : (
            <p className={`small strong tone-${status.tone}`}>{status.text}</p>
          )}
          {task.agent_running && task.current_log && (
            <LiveTail key={task.current_log} project={app.project} slug={task.slug} log={task.current_log} />
          )}
          {task.phase === "building" && task.plan_progress && <BuildProgress progress={task.plan_progress} />}
          {task.route && PULL_REQUEST_PHASES.includes(task.phase) && <p className="small muted">{routeName(task.route.kind)}</p>}
        </>
      )}
      {need === "start" && (
        <button
          type="button"
          className="button compact"
          disabled={!readiness.ready}
          title={readiness.ready ? undefined : "The project is not ready"}
          onClick={() => app.act(() => startPlanning(app.project, task.slug))}
        >
          Start planning
        </button>
      )}
      {PULL_REQUEST_PHASES.includes(task.phase) && ended === undefined && <OpenPullRequest task={task} />}
    </article>
  );
}

/** The skeleton of a card whose title the factory is making: a spinner and "Naming the task…". */
function TitlePendingCard() {
  return (
    <article className="card card-skeleton" aria-busy="true">
      <span className="spinner" aria-hidden="true" />
      <span className="small muted">Naming the task…</span>
    </article>
  );
}

/** The phases a task's pull request is open in. */
const PULL_REQUEST_PHASES: readonly Phase[] = ["review", "revise", "merging"];

/** "<done> of <total> tasks done" and a <progress> named "Build progress". */
function BuildProgress({ progress }: { progress: PlanProgress }) {
  return (
    <>
      <p className="small muted">{buildProgressText(progress)}</p>
      <progress aria-label="Build progress" value={progress.done} max={progress.total} />
    </>
  );
}

/** "Open pull request", opening it outside the app. */
export function OpenPullRequest({ task }: { task: Task }) {
  const app = useApp();
  return (
    <button type="button" className="button compact" onClick={() => openOutside(task.pull_request_url ?? "").catch((error) => app.notify(messageOf(error)))}>
      Open pull request
    </button>
  );
}

/** "Open pull request" and "Close if merged", for a task the factory could not close. */
export function PublishedActions({ task }: { task: Task }) {
  const app = useApp();
  const [checking, setChecking] = useState(false);

  /** The factory only closes a task whose pull request is merged. "Not
   * yet" is an answer here, not an error. */
  const close = async () => {
    setChecking(true);
    try {
      await factory.close(app.project, task.slug);
      app.notify("Pull request merged. Task closed.");
    } catch (error) {
      if (error instanceof Refusal && error.code === "pull-request-not-merged") {
        app.notify("Not merged yet. Merge the pull request on GitHub, then close the task.");
      } else {
        await app.act(() => Promise.reject(error));
      }
    } finally {
      setChecking(false);
    }
  };

  return (
    <>
      <OpenPullRequest task={task} />
      <button type="button" className="button compact" disabled={checking} onClick={close}>
        {checking ? "Checking the pull request…" : "Close if merged"}
      </button>
    </>
  );
}
