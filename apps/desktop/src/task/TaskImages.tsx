import { useEffect, useState } from "react";
import type { Attachment } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { useObjectUrl } from "../app/use-object-url";
import { messageOf } from "../shared/error-message";
import { Dialog } from "../dialogs/Dialog";

/** The task's images; each opens at full size in a dialog, and with `onRemove` offers to remove it. */
export function TaskImages({ slug, attachments, onRemove }: { slug: string; attachments: Attachment[]; onRemove?: (name: string) => void }) {
  if (attachments.length === 0) {
    return null;
  }
  return (
    <ul className="thumbnails" aria-label="Images">
      {attachments.map((attachment) => (
        <li key={attachment.name}>
          <TaskImage slug={slug} name={attachment.name} />
          {onRemove && (
            <button type="button" className="remove" aria-label={`Remove ${attachment.name}`} onClick={() => onRemove(attachment.name)}>
              ×
            </button>
          )}
        </li>
      ))}
    </ul>
  );
}

/** One image of the task, read from the factory: a thumbnail that opens it. */
export function TaskImage({ slug, name }: { slug: string; name: string }) {
  const { project, notify } = useApp();
  const factory = useFactory();
  const [blob, setBlob] = useState<Blob>();
  const [open, setOpen] = useState(false);
  const url = useObjectUrl(blob);

  useEffect(() => {
    let live = true;
    factory.attachment(project, slug, name).then(
      (read) => live && setBlob(read),
      (error: unknown) => live && notify(messageOf(error)),
    );
    return () => {
      live = false;
    };
  }, [factory, project, notify, slug, name]);

  return (
    <>
      <button type="button" className="thumbnail-button" aria-label={`Open ${name}`} onClick={() => setOpen(true)}>
        <img className="thumbnail" src={url} alt={name} />
      </button>
      {open && (
        <Dialog title={name} wide onClose={() => setOpen(false)}>
          <img className="full-image" src={url} alt={name} />
        </Dialog>
      )}
    </>
  );
}
