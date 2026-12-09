import { useState } from "react";
import type { GateCheck, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { ImageDrop } from "../app/ImageDrop";
import { sendAnswer } from "../app/moves";
import { messageOf } from "../shared/error-message";
import { phaseLabel } from "../board/phase-label";

type Checks =
  | { status: "not-run" }
  | { status: "running" }
  | { status: "failed"; message: string }
  | { status: "done"; checks: GateCheck[] };

/** Why a task stopped without a question: what failed last, the checks
 * themselves when asked for, and the human's answer to it. */
export function ChecksPanel({ task, onDone }: { task: Task; onDone: () => void }) {
  return (
    <div className="form">
      <div>
        <h1>
          {phaseLabel(task.phase)} stopped: {task.blocked}
        </h1>
        {task.failed_checks && <p className="muted">The last attempt failed: {task.failed_checks}.</p>}
      </div>
      <RunChecks task={task} />
      <YourAnswer slug={task.slug} phase={phaseLabel(task.phase).toLowerCase()} onDone={onDone} />
    </div>
  );
}

/** The checks of the phase, run only when asked: a full build never starts by itself. */
export function RunChecks({ task, title = "Checks" }: { task: Task; title?: string }) {
  const app = useApp();
  const factory = useFactory();
  const [checks, setChecks] = useState<Checks>({ status: "not-run" });

  const run = () => {
    setChecks({ status: "running" });
    factory
      .gate(app.project, task.slug)
      .then((result) => setChecks({ status: "done", checks: result }))
      .catch((error) => setChecks({ status: "failed", message: messageOf(error) }));
  };

  return (
    <section className="field">
      <div className="actions center">
        <h2 className="grow">{title}</h2>
        <span className="muted" role="status">
          {checks.status === "running" && "Running the checks in the worktree…"}
          {checks.status === "done" && "Run just now in the worktree"}
        </span>
        <button type="button" className="button compact" disabled={checks.status === "running"} onClick={run}>
          {checks.status === "not-run" ? "Run the checks now" : "Run checks again"}
        </button>
      </div>
      {checks.status === "not-run" && (
        <p className="muted">Runs the build, the tests and the lint in the worktree to show what fails and why. It can take a while.</p>
      )}
      {checks.status === "failed" && <p className="notice danger">{checks.message}</p>}
      {checks.status === "done" && <CheckList checks={checks.checks} />}
    </section>
  );
}

/** Each check with a tick or a cross, and the output of the ones that failed. */
export function CheckList({ checks }: { checks: GateCheck[] }) {
  const failed = checks.filter((check) => !check.passed);
  return (
    <>
      <ul className="check-list" aria-label="Checks">
        {checks.map((check) => (
          <li key={check.name} className={check.passed ? "check-passed" : "check-failed"}>
            <span className="check-mark" role="img" aria-label={check.passed ? "Passed" : "Failed"}>
              {check.passed ? "✓" : "✕"}
            </span>
            <span>{check.name}</span>
          </li>
        ))}
      </ul>
      {failed.map((check) => (
        <pre key={check.name} className="output" aria-label={`Output of ${check.name}`}>
          {check.detail}
        </pre>
      ))}
    </>
  );
}

/** The human's answer to a blocked task: an optional comment and images, sent to resume its phase. */
function YourAnswer({ slug, phase, onDone }: { slug: string; phase: string; onDone: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const [comment, setComment] = useState("");
  const [images, setImages] = useState<File[]>([]);
  const [busy, setBusy] = useState(false);

  const send = async () => {
    setBusy(true);
    const went = await app.act(() => sendAnswer(factory, app.project, slug, { questions: {}, findings: {}, comment }, images));
    setBusy(false);
    if (went) {
      app.notify(`Answer sent. An agent resumed ${phase}.`);
      onDone();
    }
  };

  return (
    <section className="move" aria-label="Your answer">
      <h2>Your answer</h2>
      <p>Fix the cause in the worktree, or tell the agent what to do. A fresh agent starts with your comment and the attempt count back at zero.</p>
      <label htmlFor="blocked-comment" className="strong">
        Comment for the agent (optional)
      </label>
      <ImageDrop images={images} onAdd={(added) => setImages([...images, ...added])} onRemove={(removed) => setImages(images.filter((image) => image !== removed))} disabled={busy}>
        <textarea id="blocked-comment" className="input" rows={4} value={comment} onChange={(event) => setComment(event.target.value)} />
      </ImageDrop>
      <button type="button" className="button primary" disabled={busy} onClick={() => void send()}>
        {busy ? "Sending…" : `Answer and resume ${phase}`}
      </button>
    </section>
  );
}
