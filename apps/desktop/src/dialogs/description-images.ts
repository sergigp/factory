import type { EditedText } from "./edited-text";

const EXTENSIONS: Record<string, string> = { "image/png": "png", "image/jpeg": "jpg", "image/gif": "gif", "image/webp": "webp" };
/** The longest stem the factory keeps. */
const MAX_STEM = 40;
/** An image reference; its second group is the name referenced. */
const REFERENCE = /(!\[[^\]]*\]\()([^)\s]+)\)/g;

/** A file-safe name for `file`, unique among `taken`: `<stem>[-n].<ext by media type>`. */
export function imageName(file: File, taken: readonly string[]): string {
  const stem =
    file.name
      .replace(/\.[^.]*$/, "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-/, "")
      .slice(0, MAX_STEM)
      .replace(/-$/, "") || "image";
  return freeName(stem, EXTENSIONS[file.type] ?? "png", taken, 1);
}

/** `file` renamed (same bytes and type). */
export function renamed(file: File, name: string): File {
  return new File([file], name, { type: file.type });
}

/** `![<stem>](<name>)` per name, each on a line of its own, at the cursor; cursor after them. */
export function insertReferences({ text, end }: EditedText, names: readonly string[]): EditedText {
  // After a selection, never over it.
  const before = text.slice(0, end);
  const lead = before === "" || before.endsWith("\n") ? "" : "\n";
  const inserted = `${before}${lead}${names.map(reference).join("\n")}\n`;
  return { text: `${inserted}${text.slice(end).replace(/^\n/, "")}`, start: inserted.length, end: inserted.length };
}

/** The images the text references, once each, in order of first reference. */
export function referencedImages(text: string, images: readonly File[]): File[] {
  return [...new Set(referencedNames(text))].flatMap((name) => images.find((image) => image.name === name) ?? []);
}

/** The text without any reference to `name`, nor the lines that leaves blank. */
export function withoutReferences(text: string, name: string): string {
  return text
    .split("\n")
    .flatMap((line) => {
      const kept = line.replace(REFERENCE, (match, _opening, referenced) => (referenced === name ? "" : match));
      return kept !== line && kept.trim() === "" ? [] : [kept];
    })
    .join("\n");
}

/** Each `(<dialog name>)` of an image reference replaced by the stored name. */
export function withStoredNames(text: string, stored: ReadonlyMap<string, string>): string {
  return text.replace(REFERENCE, (_match, opening: string, referenced: string) => `${opening}${stored.get(referenced) ?? referenced})`);
}

/** The text with a reference line appended for each name it does not reference. */
export function withMissingReferences(text: string, names: readonly string[]): string {
  const referenced = referencedNames(text);
  const missing = names.filter((name) => !referenced.includes(name));
  if (missing.length === 0) {
    return text;
  }
  const before = text.replace(/\n+$/, "");
  return `${before}${before === "" ? "" : "\n\n"}${missing.map(reference).join("\n")}`;
}

/** `name` without the number the factory puts in front of a stored attachment (`01-sketch.png` → `sketch.png`); unchanged without one. */
export function withoutStoredNumber(name: string): string {
  return name.replace(/^\d{2,}-/, "");
}

/** The text to add a task with: no reference to `names`, nor the lines that leaves blank; the whole text when no word is left. */
export function textForNaming(text: string, names: readonly string[]): string {
  const words = names.reduce(withoutReferences, text);
  // Markup alone (`- `, `## `) names nothing: the factory derives a name from letters and digits.
  return /[\p{L}\p{N}]/u.test(words) ? words : text;
}

function reference(name: string): string {
  return `![${name.replace(/\.[^.]*$/, "")}](${name})`;
}

function referencedNames(text: string): string[] {
  return Array.from(text.matchAll(REFERENCE), (match) => match[2] ?? "");
}

function freeName(stem: string, extension: string, taken: readonly string[], n: number): string {
  const name = n === 1 ? `${stem}.${extension}` : `${stem}-${n}.${extension}`;
  return taken.includes(name) ? freeName(stem, extension, taken, n + 1) : name;
}
