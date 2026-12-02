import { useState } from "react";
import { useApp } from "../app/app-context";
import { addTask, startPlanning } from "../app/moves";
import { Dialog } from "./Dialog";

/** Captures a task: what is wanted, and optionally its short name. */
export function NewTaskDialog({ onClose }: { onClose(): void }) {
  const app = useApp();
  const [description, setDescription] = useState("");
  const [slug, setSlug] = useState("");
  const [busy, setBusy] = useState(false);
  const empty = description.trim() === "";

  const add = async (start: boolean) => {
    setBusy(true);
    const done = await app.act(async () => {
      const task = await addTask(app.project, description, slug.trim() || null);
      if (start) {
        await startPlanning(app.project, task.slug);
      }
    });
    setBusy(false);
    if (done) {
      onClose();
    }
  };

  return (
    <Dialog
      title="New task"
      subtitle={`In ${app.project}`}
      onClose={onClose}
      footer={
        <>
          <button type="button" className="link" onClick={onClose}>
            Cancel
          </button>
          <span className="grow" />
          <button type="button" className="button" disabled={busy || empty} onClick={() => add(false)}>
            Add to backlog
          </button>
          <button type="submit" form="new-task" className="button primary" disabled={busy || empty}>
            Add and start planning
          </button>
        </>
      }
    >
      <form
        id="new-task"
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void add(true);
        }}
      >
        <div className="field">
          <label htmlFor="new-description" className="strong">
            What do you want?
          </label>
          <textarea
            id="new-description"
            className="input"
            rows={5}
            autoFocus
            placeholder="In your own words. The planner asks if something is unclear."
            value={description}
            onChange={(event) => setDescription(event.target.value)}
          />
        </div>
        <div className="field">
          <label htmlFor="new-slug" className="strong">
            Short name (optional)
          </label>
          <input
            id="new-slug"
            className="input mono"
            placeholder="derived from the description"
            value={slug}
            onChange={(event) => setSlug(event.target.value)}
          />
          <p className="small muted">Names the task, its branch and its plan. Lowercase letters, digits and dashes.</p>
        </div>
      </form>
    </Dialog>
  );
}
