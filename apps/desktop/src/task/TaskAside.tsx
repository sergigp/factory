import { useState, type ReactNode } from "react";
import { factory } from "../api/current-factory";
import { Refusal, type Readiness, type Route, type Task, type TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { ImageDrop } from "../app/ImageDrop";
import { approvePlan, copyOfTask, sendFeedback, startPlanning } from "../app/moves";
import { openInEditor } from "../app/open-outside";
import { clock, fullTime, timeInPhase, useNow } from "../app/time";
import { messageOf } from "../app/useBoard";
import { MissingItems } from "../board/ProjectNotReady";
import { OpenPullRequest, PublishedActions } from "./PullRequestActions";
import { UsageSection } from "./UsageSection";
import { agentStatus, moveTone, needOf, phaseEnteredAt, phaseLabel, reviewStatus, slugAndBranch, statusOf, type QueueEntry, type Tone } from "../board/task-text";
import { isFailed, shortText, type ActivityItem } from "./activity";
import { RouteSection } from "./RouteSection";
import { PhasePath } from "./PhasePath";
import { TaskImages } from "./TaskImages";

/** Beside a task: the human's move if there is one here, the task's
 * details, and what happened to it. */
export function TaskAside({
  detail,
  readiness,
  queued = null,
  activity,
  onSeeActivity,
  onDone,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry | null;
  activity: readonly ActivityItem[];
  onSeeActivity(): void;
  onDone(): void;
}) {
  const app = useApp();
  const now = useNow();
  const { task } = detail;
  const need = needOf(task, readiness, queued);
  const tone = moveTone(need);
  const readOnly = task.archived === true;
  const removable = !readOnly && ["backlog", "closed", "cancelled"].includes(task.phase);
  const cancellable = !readOnly && task.phase !== "closed" && task.phase !== "cancelled";
  const [draft, setDraft] = useState<string | null>(null);

  return (
    <aside className="split-aside">
      <PhaseSection detail={detail} readiness={readiness} queued={queued} />
      {need === "plan" && <Verdict slug={task.slug} onDone={onDone} />}
      {need === "blocked" && task.phase === "merging" && (
        <Move tone={tone} title="Your move">
          <p>{task.blocked}</p>
          <PublishedActions task={task} />
        </Move>
      )}
      {need === "start" && (
        <Move tone={tone} title="Your move">
          <button
            type="button"
            className="button primary"
            disabled={!readiness.ready || draft !== null}
            onClick={() => app.act(() => startPlanning(app.project, task.slug))}
          >
            Start planning
          </button>
          {!readiness.ready && <MissingItems readiness={readiness} />}
        </Move>
      )}
      {need === "agent-idle" && (
        <Move tone={tone} title="No agent is running">
          <p>{task.problem ?? "The task is ready for an agent, and none was started."}</p>
          <button type="button" className="button primary" onClick={() => app.act(() => factory.run(app.project, task.slug))}>
            Start agent
          </button>
        </Move>
      )}
      {need === "agent" && (
        <Move tone={tone} title={agentStatus(task)}>
          <p>This page updates when the agent is done.</p>
        </Move>
      )}
      {need === "queued" && queued && (
        <Move tone={tone} title="Waiting for an agent">
          <p>
            {queued.place} of {queued.of} in the queue. An agent starts on it when one is free.
          </p>
        </Move>
      )}
      {need === "paused" && (
        <Move tone={tone} title="Waiting for the scheduler">
          <p>The scheduler is paused: no agent starts until it resumes.</p>
        </Move>
      )}
      {need === "limited" && queued && (
        <Move tone={tone} title="Waiting for the usage limit">
          <p>No agent starts until the Claude usage limit resets at {clock(queued.usage_limit_resets_at ?? "", now)}.</p>
        </Move>
      )}
      {need === "not-ready" && (
        <Move tone={tone} title="The project is not ready">
          <p>No agent starts in it until it has:</p>
          <MissingItems readiness={readiness} />
        </Move>
      )}
      {need === "review" && (
        <Move tone={tone} title="In review">
          <p>{reviewStatus(task.waiting_for)}</p>
          <OpenPullRequest task={task} />
          <button type="button" className="button" onClick={() => app.act(() => factory.run(app.project, task.slug))}>
            Check now
          </button>
        </Move>
      )}
      {need === "approve" && (
        <Move tone={tone} title="Your move">
          <p>The pull request is green and needs a person's approval.</p>
          <button type="button" className="button primary" onClick={() => app.act(() => factory.approve(app.project, task.slug))}>
            Approve
          </button>
          <OpenPullRequest task={task} />
        </Move>
      )}
      {need === "merging" && (
        <Move tone={tone} title="Merging">
          <OpenPullRequest task={task} />
        </Move>
      )}
      <Routing task={task} readOnly={readOnly} />

      <section className="field">
        <h2 className="label">Task</h2>
        <Description task={task} text={draft} setText={setDraft} />
        <p className="mono small muted">{slugAndBranch(task.slug, task.branch)}</p>
        {task.pull_request_url && <p className="mono small muted">{task.pull_request_url}</p>}
        {task.worktree && (
          <div className="actions">
            <button type="button" className="button tiny" onClick={() => openInEditor(task.worktree ?? "").catch((error) => app.notify(messageOf(error)))}>
              Open worktree in VS Code
            </button>
          </div>
        )}
        {task.phase === "cancelled" && (
          <div className="actions">
            <button
              type="button"
              className="button tiny"
              onClick={async () => {
                const copy = await copyOfTask(app.project, detail);
                if (copy.missed) {
                  app.notify("Not every image could be copied.");
                }
                app.show({ name: "new-task", copy: { description: copy.description, images: copy.images } });
              }}
            >
              Copy into a new task
            </button>
          </div>
        )}
      </section>

      <TaskImages slug={task.slug} attachments={detail.attachments} />

      <UsageSection sessions={detail.sessions} />

      {activity.length > 0 && (
        <section className="field">
          <h2 className="label">Activity</h2>
          <ol className="history" aria-label="Latest activity">
            {activity.slice(0, 3).map((item, index) => (
              <li key={`${item.at}-${index}`}>
                <span className="when muted" title={fullTime(item.at)}>
                  {clock(item.at, now)}
                </span>
                <span className={isFailed(item) ? "tone-danger" : undefined}>{shortText(item, now)}</span>
              </li>
            ))}
          </ol>
          <div className="actions">
            <button type="button" className="link" onClick={onSeeActivity}>
              See all activity
            </button>
          </div>
        </section>
      )}

      <div className="aside-foot">
        {cancellable && (
          <button type="button" className="link danger" onClick={() => app.show({ name: "cancel", slug: task.slug })}>
            Cancel task
          </button>
        )}
        {removable && (
          <button
            type="button"
            className="link danger"
            onClick={async () => {
              if (await app.act(() => factory.remove(app.project, task.slug))) {
                app.go({ name: "board" });
              }
            }}
          >
            Remove record
          </button>
        )}
      </div>
    </aside>
  );
}

/** A box of the side saying what the task waits for, styled by `tone`
 * (`move` amber for "human", `move move-agent`, `move move-neutral`). */
function Move({ tone, title, children }: { tone: Tone; title: string; children?: ReactNode }) {
  return (
    <section className={tone === "human" ? "move" : `move move-${tone}`}>
      <h2>{title}</h2>
      {children}
    </section>
  );
}

/** The route of the task, and the move that switches it. A route the
 * factory keeps human is an answer, said in passing, not an error. */
function Routing({ task, readOnly }: { task: Task; readOnly: boolean }) {
  const app = useApp();
  const [busy, setBusy] = useState(false);

  const setRoute = async (kind: Route["kind"]) => {
    setBusy(true);
    try {
      await factory.setRoute(app.project, task.slug, kind);
    } catch (error) {
      if (error instanceof Refusal && error.code === "human-route-required") {
        app.notify(error.message);
      } else {
        await app.act(() => Promise.reject(error));
      }
    } finally {
      setBusy(false);
    }
  };

  return <RouteSection task={task} onSetRoute={setRoute} busy={busy} readOnly={readOnly} />;
}

/** The task's phase as a label, and how long it has been in it. */
function PhaseSection({ detail, readiness, queued }: { detail: TaskDetail; readiness: Readiness; queued: QueueEntry | null }) {
  const now = useNow();
  const { task } = detail;
  const tone = statusOf(task, readiness, now, queued).tone;
  const enteredAt = phaseEnteredAt(detail.history, task.phase);
  return (
    <section className="field" aria-label="Phase">
      <span className={`pill phase-label tone-${tone}`}>{phaseLabel(task.phase)}</span>
      {enteredAt !== undefined && <span className="small muted">In this phase: {timeInPhase(enteredAt, now)}</span>}
      <PhasePath history={detail.history} />
    </section>
  );
}

/** The description of the task; in the backlog, with "Edit description".
 * The draft being typed, if any, is the side's: Start planning waits for it. */
function Description({ task, text, setText }: { task: Task; text: string | null; setText(text: string | null): void }) {
  const app = useApp();

  const save = async (description: string) => {
    if (await app.act(() => factory.edit(app.project, task.slug, description))) {
      setText(null);
      app.notify("Description saved.");
    }
  };

  if (text === null || task.phase !== "backlog") {
    return (
      <>
        <p>{task.description}</p>
        {task.phase === "backlog" && (
          <div className="actions">
            <button type="button" className="button tiny" onClick={() => setText(task.description)}>
              Edit description
            </button>
          </div>
        )}
      </>
    );
  }
  const nothingToSave = text.trim() === "" || text.trim() === task.description;
  return (
    <div className="form">
      <label htmlFor="task-description" className="strong">
        Description
      </label>
      <textarea id="task-description" className="input" rows={4} value={text} onChange={(event) => setText(event.target.value)} />
      <div className="actions">
        <button type="button" className="button primary" disabled={nothingToSave} onClick={() => save(text)}>
          Save description
        </button>
        <button type="button" className="button" onClick={() => setText(null)}>
          Discard changes
        </button>
      </div>
    </div>
  );
}

function Verdict({ slug, onDone }: { slug: string; onDone(): void }) {
  const app = useApp();
  const [text, setText] = useState("");
  const [images, setImages] = useState<File[]>([]);
  const [busy, setBusy] = useState(false);

  const move = async (work: () => Promise<void>, said: string) => {
    setBusy(true);
    const went = await app.act(work);
    setBusy(false);
    if (went) {
      app.notify(said);
      onDone();
    }
  };

  return (
    <section className="move">
      <h2>Your verdict</h2>
      <button type="button" className="button primary" disabled={busy} onClick={() => move(() => approvePlan(app.project, slug), "Plan approved. An agent started building.")}>
        Approve plan, start building
      </button>
      <label htmlFor="verdict-feedback" className="strong">
        Or send it back
      </label>
      <ImageDrop images={images} onChange={setImages} disabled={busy}>
        <textarea
          id="verdict-feedback"
          className="input"
          rows={3}
          placeholder="What should change in the plan?"
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </ImageDrop>
      <button
        type="button"
        className="button"
        disabled={busy || text.trim() === ""}
        onClick={() => move(() => sendFeedback(app.project, slug, text, images), "Feedback sent. The task is back in Planning.")}
      >
        Send feedback, plan again
      </button>
    </section>
  );
}

