import { useState } from "react";
import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { addTask, attachImages, startPlanning } from "../app/moves";
import { Dialog } from "./Dialog";
import { TextLink } from "../ui/TextLink";
import { MarkdownEditor } from "./MarkdownEditor";

type Missed = "planning" | "images" | "references";

/** Captures a task: what is wanted. A task added whose images, references or
 * planning were refused stays here, added, to start planning it. */
export function NewTaskDialog({ copy, onClose }: { copy?: { description: string; images: File[] }; onClose(): void }) {
  const app = useApp();
  const [description, setDescription] = useState(copy?.description ?? "");
  const [images, setImages] = useState<readonly File[]>(copy?.images ?? []);
  const [busy, setBusy] = useState(false);
  /** The task added whose images or planning were refused; null until then. */
  const [added, setAdded] = useState<{ task: Task; missed: Missed } | null>(null);
  const empty = description.trim() === "";
  const locked = added !== null;

  const add = async (start: boolean) => {
    setBusy(true);
    const done = await app.act(async () => {
      const task = await addTask(app.project, description);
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
          <MarkdownEditor
            id="new-description"
            value={description}
            images={images}
            locked={locked}
            hint=""
            onChange={(value, taken) => {
              setDescription(value);
              setImages(taken);
            }}
          />
        </div>
      </form>
    </Dialog>
  );
}
