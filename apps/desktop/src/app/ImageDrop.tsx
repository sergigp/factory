import { useState, type ReactNode } from "react";
import { filesOf, IMAGE_TYPES, imageProblem } from "./images";
import { useObjectUrl } from "./useObjectUrl";

/** Wraps a text box: takes pasted and dropped images, and "Add images";
 * shows them with "Remove <name>", and says why a file is refused. */
export function ImageDrop({
  images,
  onChange,
  disabled = false,
  children,
}: {
  images: File[];
  onChange(images: File[]): void;
  disabled?: boolean;
  children: ReactNode;
}) {
  /** Why the files last given were not taken, one line each. */
  const [problems, setProblems] = useState<string[]>([]);

  const take = (files: File[]) => {
    setProblems(files.flatMap((file) => imageProblem(file) ?? []));
    const taken = files.filter((file) => imageProblem(file) === undefined);
    if (taken.length > 0) {
      onChange([...images, ...taken]);
    }
  };

  return (
    <div
      className="image-drop"
      onPaste={(event) => {
        const files = filesOf(event.clipboardData);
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
        take(filesOf(event.dataTransfer));
      }}
    >
      {children}
      {images.length > 0 && (
        <ul className="thumbnails" aria-label="Images to attach">
          {images.map((image, index) => (
            <li key={`${image.name}-${index}`}>
              <Thumbnail image={image} />
              {!disabled && (
                <button
                  type="button"
                  className="remove"
                  aria-label={`Remove ${image.name}`}
                  onClick={() => onChange(images.filter((_, other) => other !== index))}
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
    </div>
  );
}

function Thumbnail({ image }: { image: File }) {
  const url = useObjectUrl(image);
  return <img className="thumbnail" src={url} alt={image.name} />;
}
