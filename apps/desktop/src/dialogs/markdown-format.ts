import type { EditedText } from "./edited-text";

export type MarkdownFormat = "heading" | "bold" | "italic" | "list" | "code" | "link";

export function formatSelection(edited: EditedText, format: MarkdownFormat): EditedText {
  return edited;
}
