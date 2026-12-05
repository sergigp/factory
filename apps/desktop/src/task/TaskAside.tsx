import { useState, type ReactNode } from "react";
import { factory } from "../api/current-factory";
import type { Readiness, Task, TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { ImageDrop } from "../app/ImageDrop";
import { approvePlan, sendAnswer, sendFeedback, startPlanning } from "../app/moves";
import { openInEditor } from "../app/open-outside";
import { clock, timeInPhase, useNow } from "../app/time";
import { messageOf } from "../app/useBoard";
import { MissingItems } from "../board/ProjectNotReady";
import { PublishedActions } from "../board/TaskCard";
import { UsageSection } from "./UsageSection";
import { agentStatus, historyLine, moveTone, needOf, phaseEnteredAt, phaseLabel, slugAndBranch, statusOf, type QueueEntry, type Tone } from "../board/task-text";
import { TaskImages } from "./TaskImages";

/** Beside a task: the human's move if there is one here, the task's
 * details, and what happened to it. */
export function TaskAside({
  detail,
  readiness,
  queued = null,
  onDone,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry | null;
  onDone(): void;
}) {
  const app = useApp();
  const now = useNow();
  const { task } = detail;
  const need = needOf(task, readiness, queued);
  const tone = moveTone(need);
  const removable = ["backlog", "closed", "cancelled"].includes(task.phase);
  const cancellable = task.phase !== "closed" && task.phase !== "cancelled";
  const [draft, setDraft] = useState<string | null>(null);

  return (
    <aside className="split-aside">
      <PhaseSection detail={detail} readiness={readiness} queued={queued} />
      {need === "plan" && <Verdict slug={task.slug} onDone={onDone} />}
      {need === "blocked" && <Comment slug={task.slug} phase={phaseLabel(task.phase).toLowerCase()} onDone={onDone} />}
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
      {need === "merge" && (
        <Move tone={tone} title="Your move">
          <p>Review and merge the pull request on GitHub, then close the task.</p>
          <PublishedActions task={task} />
        </Move>
      )}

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
      </section>

      <TaskImages slug={task.slug} attachments={detail.attachments} />

      <UsageSection sessions={detail.sessions} />

      <section className="field">
        <h2 className="label">History</h2>
        <ol className="history">
          {[...detail.history].reverse().map((entry, index) => {
            const line = historyLine(entry);
            return (
              <li key={`${entry.at}-${index}`}>
                <span className="when muted">{clock(entry.at, now)}</span>
                <span>
                  {line.text}
                  {line.log !== undefined && (
                    <>
                      {" "}
                      <button type="button" className="link" onClick={() => app.show({ name: "log", slug: task.slug, log: line.log ?? "" })}>
                        Open log
                      </button>
                    </>
                  )}
                </span>
              </li>
            );
          })}
        </ol>
      </section>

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

function Comment({ slug, phase, onDone }: { slug: string; phase: string; onDone(): void }) {
  const app = useApp();
  const [comment, setComment] = useState("");
  const [images, setImages] = useState<File[]>([]);
  const [busy, setBusy] = useState(false);

  const send = async () => {
    setBusy(true);
    const went = await app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment }, images));
    setBusy(false);
    if (went) {
      app.notify(`Answer sent. An agent resumed ${phase}.`);
      onDone();
    }
  };

  return (
    <section className="move">
      <h2>Your answer</h2>
      <p>Fix the cause in the worktree, or tell the agent what to do. A fresh agent starts with your comment and the attempt count back at zero.</p>
      <label htmlFor="blocked-comment" className="strong">
        Comment for the agent (optional)
      </label>
      <ImageDrop images={images} onChange={setImages} disabled={busy}>
        <textarea id="blocked-comment" className="input" rows={4} value={comment} onChange={(event) => setComment(event.target.value)} />
      </ImageDrop>
      <button type="button" className="button primary" disabled={busy} onClick={send}>
        {busy ? "Sending…" : `Answer and resume ${phase}`}
      </button>
    </section>
  );
}
