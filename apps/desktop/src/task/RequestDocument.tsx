import { useState } from "react";
import type { TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { ImageDrop } from "../app/ImageDrop";
import { attachImages } from "../app/moves";
import { shortDate } from "../app/time";
import { messageOf } from "../shared/error-message";
import type { Autosave } from "../app/use-autosave";
import { PlanMarkdown } from "./PlanMarkdown";
import { TaskImages } from "./TaskImages";

const SAVE_STATES: Record<Autosave["state"], string> = { saved: "● Saved", saving: "Saving…", unsaved: "Unsaved changes" };

/** The human's request and its images. With `request` (a backlog task) it is edited in place. */
export function RequestDocument({ detail, request }: { detail: TaskDetail; request: Autosave | undefined }) {
  const app = useApp();
  const factory = useFactory();
  const [editing, setEditing] = useState(false);
  const { task, attachments } = detail;
  const written = detail.history.find((entry) => entry.event === "created")?.at;
  const text = request?.text ?? task.description;
  const edit = editing && request !== undefined;

  const copy = () =>
    navigator.clipboard.writeText(text).then(
      () => app.notify("Request copied."),
      (error: unknown) => app.notify(messageOf(error)),
    );
  const read = () => {
    setEditing(false);
    void request?.flush();
  };

  return (
    <>
      <div className="document-head">
        <h2>Your request</h2>
        {written !== undefined && <span className="small muted">written {shortDate(written)}</span>}
        {request && (
          <span className="small muted" role="status">
            {SAVE_STATES[request.state]}
          </span>
        )}
        <span className="grow" />
        {request && (
          <div className="filters" role="group" aria-label="Request mode">
            <button type="button" className="filter" aria-pressed={!edit} onClick={read}>
              Read
            </button>
            <button type="button" className="filter" aria-pressed={edit} onClick={() => setEditing(true)}>
              Edit
            </button>
          </div>
        )}
        <button type="button" className="button compact" onClick={() => void copy()}>
          Copy
        </button>
      </div>
      {edit ? (
        <div className="request-editor">
          <textarea className="input mono" aria-label="Markdown" rows={16} value={request.text} onChange={(event) => request.type(event.target.value)} />
          <section className="markdown" aria-label="Preview">
            <PlanMarkdown markdown={request.text} />
          </section>
        </div>
      ) : (
        <div className="markdown">
          <PlanMarkdown markdown={text} />
        </div>
      )}
      <TaskImages
        slug={task.slug}
        attachments={attachments}
        onRemove={edit ? (name) => void app.act(() => factory.detach(app.project, task.slug, name)) : undefined}
      />
      {edit && (
        <ImageDrop images={[]} onAdd={(images) => void app.act(() => attachImages(factory, app.project, task.slug, images))} onRemove={() => {}}>
          {undefined}
        </ImageDrop>
      )}
    </>
  );
}
