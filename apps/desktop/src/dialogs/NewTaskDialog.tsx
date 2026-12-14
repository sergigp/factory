import { useEffect, useRef, useState } from "react";
import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { addTask, attachImages, editDescription, startPlanning } from "../app/moves";
import { isMacPlatform, isSubmitShortcut, submitShortcutLabel } from "../app/submit-shortcut";
import { imageName, referencedImages, renamed, textForNaming, withMissingReferences, withoutStoredNumber, withStoredNames } from "./description-images";
import { Dialog } from "./Dialog";
import { TextLink } from "../ui/TextLink";
import { MarkdownEditor } from "./MarkdownEditor";

type Missed = "planning" | "images" | "references";

const MISSED: Record<Missed, string> = {
  planning: "Planning did not start.",
  images: "Not every image was attached.",
  references: "Its description does not point at its images.",
};

/** Captures a task: what is wanted. A task added whose images, references or
 * planning were refused stays here, added, to start planning it. */
export function NewTaskDialog({ copy, onClose }: { copy?: { description: string; images: File[] }; onClose: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const [copied] = useState(() => copyForDialog(copy));
  const [description, setDescription] = useState(copied.description);
  const [images, setImages] = useState<readonly File[]>(copied.images);
  const [autoBuild, setAutoBuild] = useState(false);
  const [busy, setBusy] = useState(false);
  /** The task added whose images, references or planning were refused; undefined until then. */
  const [added, setAdded] = useState<{ task: Task; missed: Missed }>();
  const empty = description.trim() === "";
  const locked = added !== undefined;
  const mac = isMacPlatform(`${navigator.platform} ${navigator.userAgent}`);

  const form = useRef<HTMLFormElement>(null);

  // On the window, not the form: a button disabled while it works drops the focus out of the dialog.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!isSubmitShortcut(event, mac)) {
        return;
      }
      event.preventDefault();
      if (!busy && (locked || !empty)) {
        form.current?.requestSubmit();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [mac, busy, locked, empty]);

  const add = async (start: boolean) => {
    setBusy(true);
    const done = await app.act(async () => {
      const referenced = referencedImages(description, images);
      const names = referenced.map((image) => image.name);
      const task = await addTask(factory, app.project, textForNaming(description, names), autoBuild);
      const missing = (missed: Missed) => (error: unknown) => {
        setAdded({ task, missed });
        throw error;
      };
      const stored = await attachImages(factory, app.project, task.slug, referenced).catch(missing("images"));
      if (stored.length > 0) {
        const storedNames = new Map(stored.map((attachment, index) => [names[index] ?? "", attachment.name]));
        await editDescription(factory, app.project, task.slug, withStoredNames(description, storedNames)).catch(missing("references"));
      }
      if (start) {
        await startPlanning(factory, app.project, task.slug).catch(missing("planning"));
      }
    });
    setBusy(false);
    if (done) {
      onClose();
    }
  };

  const plan = async (task: Task) => {
    setBusy(true);
    const done = await app.act(() => startPlanning(factory, app.project, task.slug));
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
          {!added && <span className="small muted">{submitShortcutLabel(mac)} adds and plans</span>}
          {added ? (
            <button type="submit" form="new-task" className="button primary" disabled={busy}>
              Start planning
            </button>
          ) : (
            <>
              <button type="button" className="button" disabled={busy || empty} onClick={() => void add(false)}>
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
        ref={form}
        id="new-task"
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void (added ? plan(added.task) : add(true));
        }}
      >
        {added && (
          <p className="strong">
            Added to the backlog as {added.task.slug}. {MISSED[added.missed]}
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
            hint={`Paste (${mac ? "⌘V" : "Ctrl+V"}) or drop a screenshot: it goes in where your cursor is. Removing one here also takes it out of the text.`}
            onChange={(value, taken) => {
              setDescription(value);
              setImages(taken);
            }}
          />
        </div>
        <div className="field">
          <label className="check">
            <input type="checkbox" checked={autoBuild} disabled={busy || locked} aria-describedby="new-auto-build-hint" onChange={(event) => setAutoBuild(event.target.checked)} />
            <span>Auto build</span>
          </label>
          <span id="new-auto-build-hint" className="small muted">
            Once the plan is ready, building starts without your approval.
          </span>
        </div>
      </form>
    </Dialog>
  );
}

/** A copy's images under the dialog's names, without the factory's number, each referenced by its description so that it is attached. */
function copyForDialog(copy: { description: string; images: File[] } | undefined): { description: string; images: File[] } {
  const originals = copy?.images ?? [];
  const images = originals.reduce<File[]>((all, file) => {
    const name = imageName(renamed(file, withoutStoredNumber(file.name)), all.map((image) => image.name));
    return [...all, renamed(file, name)];
  }, []);
  const names = images.map((image) => image.name);
  const description = withStoredNames(copy?.description ?? "", new Map(originals.map((file, index) => [file.name, names[index] ?? file.name])));
  return { description: withMissingReferences(description, names), images };
}
