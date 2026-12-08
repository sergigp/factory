import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { ImageDrop } from "./ImageDrop";

it("should take pasted images", () => {
  const { added } = renderDrop();

  const allowed = fireEvent.paste(textBox(), { clipboardData: carrying(image("a.png", "image/png"), image("b.jpg", "image/jpeg")) });

  expect([allowed, names(added)]).toEqual([false, [["a.png", "b.jpg"]]]);
});

it("should leave a paste of text to the text box", () => {
  const { added } = renderDrop();

  const allowed = fireEvent.paste(textBox(), { clipboardData: { items: [{ kind: "string", type: "text/plain", getAsFile: () => null }], files: [], types: ["text/plain"] } });

  expect([allowed, names(added)]).toEqual([true, []]);
});

it("should take dropped images", () => {
  const { added } = renderDrop();

  const over = fireEvent.dragOver(textBox());
  const allowed = fireEvent.drop(textBox(), { dataTransfer: carrying(image("mockup.webp", "image/webp")) });

  expect([over, allowed, names(added)]).toEqual([false, false, [["mockup.webp"]]]);
});

it("should take images picked with Add images", async () => {
  const user = userEvent.setup();
  const { added } = renderDrop();

  await user.upload(screen.getByLabelText("Add images"), [image("a.gif", "image/gif"), image("b.png", "image/png")]);

  expect(names(added)).toEqual([["a.gif", "b.png"]]);
});

it("should take the images of a drop and say why the other files are not taken", () => {
  const { added } = renderDrop();

  fireEvent.drop(textBox(), { dataTransfer: carrying(image("notes.pdf", "application/pdf"), image("ok.png", "image/png"), tooLarge("huge.png")) });

  expect([names(added), problems()]).toEqual([[["ok.png"]], ["notes.pdf is not a PNG, JPEG, GIF or WebP image", "huge.png is over 10 MiB"]]);
});

it("should take nothing if no file is an image", () => {
  const { added } = renderDrop();

  fireEvent.drop(textBox(), { dataTransfer: carrying(image("notes.pdf", "application/pdf")) });

  expect([names(added), problems()]).toEqual([[], ["notes.pdf is not a PNG, JPEG, GIF or WebP image"]]);
});

it("should forget why files were not taken once images are taken", () => {
  const { added } = renderDrop();
  fireEvent.drop(textBox(), { dataTransfer: carrying(image("notes.pdf", "application/pdf")) });

  fireEvent.drop(textBox(), { dataTransfer: carrying(image("ok.png", "image/png")) });

  expect([names(added), problems()]).toEqual([[["ok.png"]], []]);
});

it("should show its images and remove the one asked", async () => {
  const user = userEvent.setup();
  const bug = image("bug.png", "image/png");
  const { removed } = renderDrop([bug, image("layout.png", "image/png")]);

  const shown = thumbnails();
  await user.click(screen.getByRole("button", { name: "Remove bug.png" }));

  expect([shown, removed]).toEqual([["bug.png", "layout.png"], [bug]]);
});

it("should show the hint", () => {
  renderDrop([], { hint: "Paste or drop screenshots" });

  expect(screen.getByText("Paste or drop screenshots")).toBeInTheDocument();
});

it("should ignore pastes and drops and offer nothing if disabled", () => {
  const { added } = renderDrop([image("bug.png", "image/png")], { disabled: true, hint: "Paste or drop screenshots" });

  const pasted = fireEvent.paste(textBox(), { clipboardData: carrying(image("a.png", "image/png")) });
  const over = fireEvent.dragOver(textBox());
  const dropped = fireEvent.drop(textBox(), { dataTransfer: carrying(image("notes.pdf", "application/pdf")) });

  expect([pasted, over, dropped, names(added), problems(), thumbnails()]).toEqual([true, true, true, [], [], ["bug.png"]]);
  expect([
    screen.queryByRole("button", { name: "Remove bug.png" }),
    screen.queryByLabelText("Add images"),
    screen.queryByText("Paste or drop screenshots"),
  ]).toEqual([null, null, null]);
});

/** Renders the drop around a text box with `images`; what it hands on is
 * written down, in order. */
function renderDrop(images: File[] = [], options: { disabled?: boolean; hint?: string } = {}): { added: File[][]; removed: File[] } {
  const handed = { added: [] as File[][], removed: [] as File[] };
  render(
    <ImageDrop images={images} onAdd={(taken) => handed.added.push(taken)} onRemove={(image) => handed.removed.push(image)} disabled={options.disabled} hint={options.hint}>
      <textarea aria-label="Description" />
    </ImageDrop>,
  );
  return handed;
}

function textBox(): HTMLElement {
  return screen.getByLabelText("Description");
}

function image(name: string, type: string): File {
  return new File([new Uint8Array([1, 2, 3, 4])], name, { type });
}

/** A PNG one byte over 10 MiB. */
function tooLarge(name: string): File {
  return new File([new Uint8Array(10 * 1024 * 1024 + 1)], name, { type: "image/png" });
}

/** What a paste or a drop of these files carries, as a browser gives it. */
function carrying(...files: File[]): { items: { kind: string; type: string; getAsFile: () => File }[]; files: File[]; types: string[] } {
  return { items: files.map((file) => ({ kind: "file", type: file.type, getAsFile: () => file })), files, types: ["Files"] };
}

function names(added: File[][]): string[][] {
  return added.map((taken) => taken.map((file) => file.name));
}

/** Why files were not taken, as shown. */
function problems(): string[] {
  return Array.from(document.querySelectorAll(".image-problem")).map((problem) => problem.textContent);
}

/** The names of the images shown, in order. */
function thumbnails(): string[] {
  const list = screen.queryByRole("list", { name: "Images to attach" });
  return list ? within(list).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt") ?? "") : [];
}
