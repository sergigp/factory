import { useState } from "react";
import type { TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { ImageDrop } from "../app/ImageDrop";
import { approvePlan, sendFeedback } from "../app/moves";
import { elapsed, useNow } from "../app/time";
import type { Need } from "../board/need";
import { ChecksPanel } from "./ChecksPanel";
import { FindingsPanel } from "./FindingsPanel";
import { PlanGapPanel } from "./PlanGapPanel";
import { ApproveButton, OpenPullRequest, PublishedActions } from "./PullRequestActions";
import { QuestionsPanel } from "./QuestionsPanel";
import { RouteLine } from "./RouteLine";
import { askedLine, needsYouHeading } from "./state-card-text";
import type { TaskDocument } from "./task-documents";

/** The amber card of a task that waits on a human, with the form of its need. */
export function NeedsYouCard({ detail, need, onShowDocument, onDone }: { detail: TaskDetail; need: Need; onShowDocument: (document: TaskDocument) => void; onDone: () => void }) {
  const now = useNow();
  const { task } = detail;
  const open = detail.questions.filter((question) => question.status === "open");
  return (
    <section className="card state-card needs-you" aria-label="Needs you">
      <div className="state-head">
        <span className="strong tone-human">{needsYouHeading(task, need)}</span>
        <span className="small muted">{need === "questions" && open.length > 0 ? askedLine(task, open, now) : `waiting ${elapsed(task.updated_at, now)}`}</span>
      </div>
      {need === "questions" && <QuestionsPanel task={task} questions={detail.questions} onShowAnswers={() => onShowDocument("questions")} onDone={onDone} />}
      {need === "findings" && <FindingsPanel task={task} findings={detail.findings} onDone={onDone} />}
      {need === "plan-gap" && <PlanGapPanel task={task} onDone={onDone} />}
      {need === "blocked" && task.phase !== "merging" && <ChecksPanel task={task} onDone={onDone} />}
      {need === "blocked" && task.phase === "merging" && (
        <>
          <p>{task.blocked}</p>
          <div className="actions">
            <PublishedActions task={task} />
          </div>
        </>
      )}
      {need === "plan" && <Verdict slug={task.slug} onDone={onDone} />}
      {need === "approve" && (
        <>
          <p>The pull request is green and needs a person's approval.</p>
          <RouteLine task={task} />
          <div className="actions">
            <ApproveButton task={task} label="Approve" primary />
            <OpenPullRequest task={task} />
          </div>
        </>
      )}
    </section>
  );
}

function Verdict({ slug, onDone }: { slug: string; onDone: () => void }) {
  const app = useApp();
  const factory = useFactory();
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
    <section className="field" aria-label="Your verdict">
      <h2>Your verdict</h2>
      <div className="actions">
        <button type="button" className="button primary" disabled={busy} onClick={() => void move(() => approvePlan(factory, app.project, slug), "Plan approved. An agent started building.")}>
          Approve plan, start building
        </button>
      </div>
      <label htmlFor="verdict-feedback" className="strong">
        Or send it back
      </label>
      <ImageDrop images={images} onAdd={(added) => setImages([...images, ...added])} onRemove={(removed) => setImages(images.filter((image) => image !== removed))} disabled={busy}>
        <textarea
          id="verdict-feedback"
          className="input"
          rows={2}
          placeholder="What should change in the plan?"
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </ImageDrop>
      <div className="actions">
        <button
          type="button"
          className="button"
          disabled={busy || text.trim() === ""}
          onClick={() => void move(() => sendFeedback(factory, app.project, slug, text, images), "Feedback sent. The task is back in Planning.")}
        >
          Send feedback, plan again
        </button>
      </div>
    </section>
  );
}
