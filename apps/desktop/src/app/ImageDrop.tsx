import { useState, type ReactNode } from "react";
import { filesOf, IMAGE_TYPES, imageProblem } from "./images";
import { useObjectUrl } from "./use-object-url";

/** Wraps a text box: takes pasted and dropped images, and "Add images";
 * shows them with "Remove <name>", and says why a file is refused. */
export function ImageDrop({
  images,
  onAdd,
  onRemove,
  disabled = false,
  hint,
  children,
}: {
  images: readonly File[];
  onAdd: (images: File[]) => void;
  onRemove: (image: File) => void;
  disabled?: boolean;
  hint?: string;
  children: ReactNode;
}) {
  /** Why the files last given were not taken, one line each. */
  const [problems, setProblems] = useState<string[]>([]);

  const take = (files: File[]) => {
    setProblems(files.flatMap((file) => imageProblem(file) ?? []));
    const taken = files.filter((file) => imageProblem(file) === undefined);
    if (taken.length > 0) {
      onAdd(taken);
    }
  };

  return (
    <div
      className="image-drop"
      onPaste={(event) => {
        const files = filesOf(event.clipboardData ?? undefined);
        if (disabled || files.length === 0) {
          return;
        }
        event.preventDefault();
        take(files);
      }}
      onDragOver={(event) => {
        if (!disabled) {
          event.preventDefault();
        }
      }}
      onDrop={(event) => {
        if (disabled) {
          return;
        }
        event.preventDefault();
        take(filesOf(event.dataTransfer ?? undefined));
      }}
    >
      {children}
      <div className="image-strip">
        {images.length > 0 && (
          <ul className="thumbnails" aria-label="Images to attach">
            {images.map((image, index) => (
              <li key={`${image.name}-${index}`} data-name={image.name}>
                <Thumbnail image={image} />
                {!disabled && (
                  <button
                    type="button"
                    className="remove"
                    aria-label={`Remove ${image.name}`}
                    onClick={() => onRemove(image)}
                  >
                    ×
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
        {problems.map((problem) => (
          <p key={problem} className="small image-problem">
            {problem}
          </p>
        ))}
        {!disabled && (
          <label className="button tiny image-pick">
            Add images
            <input
              type="file"
              className="hidden"
              multiple
              accept={IMAGE_TYPES.join(",")}
              onChange={(event) => {
                take(Array.from(event.target.files ?? []));
                event.target.value = "";
              }}
            />
          </label>
        )}
        {!disabled && hint !== undefined && <p className="small muted image-hint">{hint}</p>}
      </div>
    </div>
  );
}

function Thumbnail({ image }: { image: File }) {
  const url = useObjectUrl(image);
  return <img className="thumbnail" src={url} alt={image.name} />;
}
