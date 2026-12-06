import { ImageDrop } from "../app/ImageDrop";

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
  onChange(value: string, images: readonly File[]): void;
}) {
  return (
    <ImageDrop
      images={images}
      onAdd={(added) => onChange(value, [...images, ...added])}
      onRemove={(removed) => onChange(value, images.filter((image) => image !== removed))}
      disabled={locked}
      hint={hint}
    >
      <textarea
        id={id}
        className="input"
        rows={5}
        autoFocus
        readOnly={locked}
        placeholder="In your own words. The planner asks if something is unclear. Paste or drop screenshots here."
        value={value}
        onChange={(event) => onChange(event.target.value, images)}
      />
    </ImageDrop>
  );
}
