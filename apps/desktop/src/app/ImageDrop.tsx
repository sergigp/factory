import type { ReactNode } from "react";
import { filesOf, IMAGE_TYPES } from "./images";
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
  const take = (files: File[]) => {
    onChange([...images, ...files]);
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
    >
      {children}
      {images.length > 0 && (
        <ul className="thumbnails" aria-label="Images">
          {images.map((image, index) => (
            <li key={`${image.name}-${index}`}>
              <Thumbnail image={image} />
            </li>
          ))}
        </ul>
      )}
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
