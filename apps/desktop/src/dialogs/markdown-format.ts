import type { EditedText } from "./edited-text";

export type MarkdownFormat = "heading" | "bold" | "italic" | "list" | "code" | "link";

export function formatSelection(edited: EditedText, format: MarkdownFormat): EditedText {
  switch (format) {
    case "bold":
      return wrapped(edited, "**", "**");
    case "italic":
      return wrapped(edited, "_", "_");
    case "code":
      return selectionOf(edited).includes("\n") ? fenced(edited) : wrapped(edited, "`", "`");
    case "heading":
      return heading(edited);
    case "list":
      return list(edited);
    case "link":
      return link(edited);
    default: {
      const unknown: never = format;
      return unknown;
    }
  }
}

function selectionOf({ text, start, end }: EditedText): string {
  return text.slice(start, end);
}

/** The selection between `before` and `after`, still selected. */
function wrapped(edited: EditedText, before: string, after: string): EditedText {
  const { text, start, end } = edited;
  return {
    text: `${text.slice(0, start)}${before}${selectionOf(edited)}${after}${text.slice(end)}`,
    start: start + before.length,
    end: end + before.length,
  };
}

function fenced(edited: EditedText): EditedText {
  const { text, start } = edited;
  const body = selectionOf(edited).replace(/\n+$/, "");
  const end = start + body.length;
  const lead = start === 0 || text[start - 1] === "\n" ? "" : "\n";
  const trail = end === text.length || text[end] === "\n" ? "" : "\n";
  return wrapped({ text, start, end }, `${lead}\`\`\`\n`, `\n\`\`\`${trail}`);
}

/** Where the line holding `at` starts. */
function lineStart(text: string, at: number): number {
  return text.slice(0, at).lastIndexOf("\n") + 1;
}

function heading({ text, start, end }: EditedText): EditedText {
  const from = lineStart(text, start);
  const marker = /^(#{1,6} )?/.exec(text.slice(from))?.[0] ?? "";
  const shifted = (at: number) => Math.max(at - marker.length, from) + 3;
  return {
    text: `${text.slice(0, from)}## ${text.slice(from + marker.length)}`,
    start: shifted(start),
    end: shifted(end),
  };
}

function list({ text, start, end }: EditedText): EditedText {
  const from = lineStart(text, start);
  // A selection that ends right after a line break does not take the next line.
  const last = end > start && text[end - 1] === "\n" ? end - 1 : end;
  const next = text.indexOf("\n", last);
  const to = next === -1 ? text.length : next;
  const items = text
    .slice(from, to)
    .split("\n")
    .map((line) => `- ${line}`)
    .join("\n");
  const result = `${text.slice(0, from)}${items}${text.slice(to)}`;
  return start === end ? { text: result, start: start + 2, end: end + 2 } : { text: result, start: from, end: from + items.length };
}

/** With a selection, `url` is left selected to type over; without, the cursor goes in the link's text. */
function link(edited: EditedText): EditedText {
  const { text, start, end } = edited;
  const label = selectionOf(edited);
  const url = start + label.length + 3;
  const result = `${text.slice(0, start)}[${label}](url)${text.slice(end)}`;
  return label === "" ? { text: result, start: start + 1, end: start + 1 } : { text: result, start: url, end: url + 3 };
}
