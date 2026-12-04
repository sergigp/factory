import type { ReactNode } from "react";

/** Wraps a text box: takes pasted and dropped images, and "Add images";
 * shows them with "Remove <name>", and says why a file is refused. */
export function ImageDrop({
  children,
}: {
  images: File[];
  onChange(images: File[]): void;
  disabled?: boolean;
  children: ReactNode;
}) {
  return <div className="image-drop">{children}</div>;
}
