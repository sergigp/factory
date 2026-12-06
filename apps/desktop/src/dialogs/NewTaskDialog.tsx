import { useState } from "react";
import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { ImageDrop } from "../app/ImageDrop";
import { addTask, attachImages, startPlanning } from "../app/moves";
import { Dialog } from "./Dialog";
import { TextLink } from "../ui/TextLink";

/** Captures a task: what is wanted, and optionally its short name. A task
 * added whose planning is refused stays here, added, to start planning it. */
export function NewTaskDialog({ copy, onClose }: { copy?: { description: string; images: File[] }; onClose(): void }) {
  const app = useApp();
  const [description, setDescription] = useState(copy?.description ?? "");
  const [slug, setSlug] = useState("");
  const [images, setImages] = useState<File[]>(copy?.images ?? []);
  const [busy, setBusy] = useState(false);
  /** The task added whose images or planning were refused; null until then. */
  const [added, setAdded] = useState<{ task: Task; missed: "planning" | "images" } | null>(null);
  const empty = description.trim() === "";
  const locked = added !== null;

  const add = async (start: boolean) => {
    setBusy(true);
    const done = await app.act(async () => {
      const task = await addTask(app.project, description, slug.trim() || null);
      await attachImages(app.project, task.slug, images).catch((error: unknown) => {
        setAdded({ task, missed: "images" });
        throw error;
      });
      if (start) {
        await startPlanning(app.project, task.slug).catch((error: unknown) => {
          setAdded({ task, missed: "planning" });
          throw error;
        });
      }
    });
    setBusy(false);
    if (done) {
      onClose();
    }
  };

  const plan = async (task: Task) => {
    setBusy(true);
    const done = await app.act(() => startPlanning(app.project, task.slug));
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
          <TextLink onClick={onClose}>
            {added ? "Close" : "Cancel"}
          </TextLink>
          <span className="grow" />
          {added ? (
            <button type="submit" form="new-task" className="button primary" disabled={busy}>
              Start planning
            </button>
          ) : (
            <>
              <button type="button" className="button" disabled={busy || empty} onClick={() => add(false)}>
                Add to backlog
              </button>
              <button type="submit" form="new-task" className="button primary" disabled={busy || empty}>
                Add and start planning
              </button>
            </>
          )}
        </>
      }
    >
      <form
        id="new-task"
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void (added ? plan(added.task) : add(true));
        }}
      >
        {added && (
          <p className="strong">
            Added to the backlog as {added.task.slug}. {added.missed === "images" ? "Not every image was attached." : "Planning did not start."}
          </p>
        )}
        <div className="field">
          <label htmlFor="new-description" className="strong">
            What do you want?
          </label>
          <ImageDrop images={images} onChange={setImages} disabled={locked}>
            <textarea
              id="new-description"
              className="input"
              rows={5}
              autoFocus
              readOnly={locked}
              placeholder="In your own words. The planner asks if something is unclear. Paste or drop screenshots here."
              value={description}
              onChange={(event) => setDescription(event.target.value)}
            />
          </ImageDrop>
        </div>
        <div className="field">
          <label htmlFor="new-slug" className="strong">
            Short name (optional)
          </label>
          <input
            id="new-slug"
            className="input mono"
            readOnly={locked}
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
