import { expect, it } from "vitest";
import type { EditedText } from "./edited-text";
import { formatSelection, type MarkdownFormat } from "./markdown-format";

it("should wrap the selection in bold, italic or code markers", () => {
  const formats: MarkdownFormat[] = ["bold", "italic", "code"];

  expect(formats.map((format) => formatted("run |cargo test| now", format))).toEqual([
    "run **|cargo test|** now",
    "run _|cargo test|_ now",
    "run `|cargo test|` now",
  ]);
});

it("should put the markers around the cursor if nothing is selected", () => {
  const formats: MarkdownFormat[] = ["bold", "italic", "code"];

  expect(formats.map((format) => formatted("Make it ||", format))).toEqual(["Make it **||**", "Make it _||_", "Make it `||`"]);
});

it("should make the selection's first line a heading", () => {
  expect([formatted("One\nW||hy\nmore", "heading"), formatted("|Why\nWhat|", "heading"), formatted("# Wh||y", "heading")]).toEqual([
    "One\n## W||hy\nmore",
    "## |Why\nWhat|",
    "## Wh||y",
  ]);
});

it("should make each selected line a list item", () => {
  expect([formatted("a\n|one\ntwo|\nb", "list"), formatted("o||ne", "list"), formatted("|one\n|two", "list")]).toEqual([
    "a\n|- one\n- two|\nb",
    "- o||ne",
    "|- one|\ntwo",
  ]);
});

it("should fence a selection over several lines", () => {
  expect([formatted("|one\ntwo|", "code"), formatted("see |one\ntwo| end", "code")]).toEqual(["```\n|one\ntwo|\n```", "see \n```\n|one\ntwo|\n```\n end"]);
});

it("should make a link with url selected", () => {
  expect(formatted("see |the design| here", "link")).toEqual("see [the design](|url|) here");
});

it("should make an empty link with the cursor in its text", () => {
  expect(formatted("see ||", "link")).toEqual("see [||](url)");
});

/** The format applied to a text whose selection is between its two `|`, marked the same way. */
function formatted(marked: string, format: MarkdownFormat): string {
  const start = marked.indexOf("|");
  const end = marked.indexOf("|", start + 1) - 1;
  const edited: EditedText = formatSelection({ text: marked.split("|").join(""), start, end }, format);
  return `${edited.text.slice(0, edited.start)}|${edited.text.slice(edited.start, edited.end)}|${edited.text.slice(edited.end)}`;
}
