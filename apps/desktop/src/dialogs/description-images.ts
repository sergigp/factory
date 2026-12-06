import type { EditedText } from "./edited-text";

/** A file-safe name for `file`, unique among `taken`: `<stem>[-n].<ext by media type>`. */
export function imageName(file: File, taken: readonly string[]): string {
  return file.name;
}

/** `file` renamed (same bytes and type). */
export function renamed(file: File, name: string): File {
  return file;
}

/** `![<stem>](<name>)` per name, each on a line of its own, at the cursor; cursor after them. */
export function insertReferences(edited: EditedText, names: readonly string[]): EditedText {
  return edited;
}

/** The images the text references, once each, in order of first reference. */
export function referencedImages(text: string, images: readonly File[]): File[] {
  return [...images];
}

/** The text without any reference to `name`, nor the lines that leaves blank. */
export function withoutReferences(text: string, name: string): string {
  return text;
}

/** Each `(<dialog name>)` of an image reference replaced by the stored name. */
export function withStoredNames(text: string, stored: ReadonlyMap<string, string>): string {
  return text;
}

/** The text with a reference line appended for each name it does not reference. */
export function withMissingReferences(text: string, names: readonly string[]): string {
  return text;
}
