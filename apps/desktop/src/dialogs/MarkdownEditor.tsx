import { useLayoutEffect, useRef, useState } from "react";
import { ImageDrop } from "../app/ImageDrop";
import { cancelLinkClicks } from "../task/inert-links";
import { PlanMarkdown } from "../task/PlanMarkdown";
import { imageName, insertReferences, referencedImages, renamed, withoutReferences } from "./description-images";
import type { EditedText } from "./edited-text";
import { formatSelection, type MarkdownFormat } from "./markdown-format";

const TOOLS: readonly { format: MarkdownFormat; name: string; face: string }[] = [
  { format: "heading", name: "Heading", face: "H" },
  { format: "bold", name: "Bold", face: "B" },
  { format: "italic", name: "Italic", face: "I" },
  { format: "list", name: "List", face: "• —" },
  { format: "code", name: "Code", face: "</>" },
  { format: "link", name: "Link", face: "Link" },
];

/** Write/Preview tabs, toolbar, text box and the strip of referenced images. */
export function MarkdownEditor({
  id,
  value,
  images,
  locked,
  hint,
  onChange,
}: {
  id: string;
  value: string;
  images: readonly File[];
  locked: boolean;
  hint: string;
  onChange: (value: string, images: readonly File[]) => void;
}) {
  const [preview, setPreview] = useState(false);
  const box = useRef<HTMLTextAreaElement>(null);
  /** The selection to leave in the text box once it shows the text of an edit. */
  const pending = useRef<EditedText | undefined>(undefined);

  // The cursor starts at the end of a text already there.
  useLayoutEffect(() => {
    const end = box.current?.value.length ?? 0;
    box.current?.setSelectionRange(end, end);
  }, []);

  useLayoutEffect(() => {
    if (pending.current) {
      box.current?.focus();
      box.current?.setSelectionRange(pending.current.start, pending.current.end);
      pending.current = undefined;
    }
  });

  const referenced = referencedImages(value, images);

  const selection = (): EditedText => ({ text: value, start: box.current?.selectionStart ?? value.length, end: box.current?.selectionEnd ?? value.length });

  const apply = (edited: EditedText, taken: readonly File[]) => {
    pending.current = edited;
    onChange(edited.text, taken);
  };

  const take = (files: File[]) => {
    const added = files.reduce<File[]>((all, file) => [...all, renamed(file, imageName(file, [...images, ...all].map((image) => image.name)))], []);
    apply(insertReferences(selection(), added.map((image) => image.name)), [...images, ...added]);
  };

  return (
    <div className="markdown-editor">
      <div className="editor-bar">
        <div className="editor-tabs" role="tablist" aria-label="Description">
          {[false, true].map((tab) => (
            <button key={String(tab)} type="button" role="tab" aria-selected={preview === tab} onClick={() => setPreview(tab)}>
              {tab ? "Preview" : "Write"}
            </button>
          ))}
        </div>
        <div className="editor-tools" role="toolbar" aria-label="Formatting">
          {TOOLS.map((tool) => (
            <button
              key={tool.format}
              type="button"
              className={`tool-${tool.format}`}
              aria-label={tool.name}
              title={tool.name}
              disabled={preview || locked}
              onClick={() => apply(formatSelection(selection(), tool.format), images)}
            >
              {tool.face}
            </button>
          ))}
        </div>
        <span className="grow" />
        <span className="small muted">Markdown</span>
      </div>
      <ImageDrop
        images={referenced}
        onAdd={take}
        onRemove={(removed) => onChange(withoutReferences(value, removed.name), images.filter((image) => image !== removed))}
        disabled={locked}
        hint={hint}
      >
        {/* Hidden, not removed, under Preview: it keeps where the cursor was. */}
        <textarea
          ref={box}
          id={id}
          className="editor-text mono"
          rows={12}
          autoFocus
          hidden={preview}
          readOnly={locked}
          placeholder="In your own words. The planner asks if something is unclear. Paste or drop screenshots here."
          value={value}
          onChange={(event) => onChange(event.target.value, images)}
        />
        {preview && (
          <div className="markdown editor-preview" role="tabpanel" aria-label="Preview" onClick={cancelLinkClicks}>
            {value.trim() === "" ? <p className="muted">Nothing to preview</p> : <PlanMarkdown markdown={value} images={images} />}
          </div>
        )}
      </ImageDrop>
    </div>
  );
}
