import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it } from "vitest";
import { withFactory } from "../test-support/render-with-factory";
import { MarkdownEditor } from "./MarkdownEditor";

const TOOLS = ["Heading", "Bold", "Italic", "List", "Code", "Link"];

it("should hand on what is typed with the images it has", async () => {
  const user = userEvent.setup();
  const bug = image("bug.png");
  const changes = renderEditor("![bug](bug.png)\n", [bug]);

  await user.type(textBox(), "ok");

  expect(changes.slice(-1)).toEqual([{ text: "![bug](bug.png)\nok", images: [bug] }]);
});

it("should start with the cursor at the end of the text", () => {
  renderEditor("Make it fast");

  expect([textBox().selectionStart, textBox().selectionEnd]).toEqual([12, 12]);
});

it("should keep the formatted selection selected, so typing replaces it", async () => {
  const user = userEvent.setup();
  renderEditor("Make it fast");
  textBox().setSelectionRange(8, 12);

  await user.click(screen.getByRole("button", { name: "Italic" }));
  await user.keyboard("quick");

  expect(textBox().value).toEqual("Make it _quick_");
});

it("should make the line of the cursor a heading", async () => {
  const user = userEvent.setup();
  const changes = renderEditor("Why\nBecause");
  textBox().setSelectionRange(1, 1);

  await user.click(screen.getByRole("button", { name: "Heading" }));

  expect(changes).toEqual([{ text: "## Why\nBecause", images: [] }]);
});

it("should show only the images the text references", () => {
  renderEditor("See ![layout](layout.png)", [image("bug.png"), image("layout.png")]);

  expect(thumbnails()).toEqual(["layout.png"]);
});

it("should take an image and its reference out when removed", async () => {
  const user = userEvent.setup();
  const bug = image("bug.png");
  const layout = image("layout.png");
  const changes = renderEditor("Broken\n![bug](bug.png)\n![layout](layout.png)\n", [bug, layout]);

  await user.click(screen.getByRole("button", { name: "Remove bug.png" }));

  expect([changes, thumbnails()]).toEqual([[{ text: "Broken\n![layout](layout.png)\n", images: [layout] }], ["layout.png"]]);
});

it("should give the text box back as it was after a preview", async () => {
  const user = userEvent.setup();
  renderEditor("**Fast**");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  const previewed = [
    screen.queryByRole("textbox"),
    within(screen.getByRole("tabpanel", { name: "Preview" })).getByText("Fast").tagName,
    TOOLS.map((name) => screen.getByRole("button", { name }).hasAttribute("disabled")),
  ];

  await user.click(screen.getByRole("tab", { name: "Write" }));

  expect(previewed).toEqual([null, "STRONG", TOOLS.map(() => true)]);
  expect([
    textBox().value,
    screen.queryByRole("tabpanel", { name: "Preview" }),
    TOOLS.map((name) => screen.getByRole("button", { name }).hasAttribute("disabled")),
  ]).toEqual(["**Fast**", null, TOOLS.map(() => false)]);
});

it("should change nothing if locked", async () => {
  const user = userEvent.setup();
  const changes = renderEditor("![bug](bug.png)\n", [image("bug.png")], { locked: true });

  await user.type(textBox(), "more");

  expect([changes, textBox().readOnly, TOOLS.map((name) => screen.getByRole("button", { name }).hasAttribute("disabled"))]).toEqual([[], true, TOOLS.map(() => true)]);
  expect([screen.queryByRole("button", { name: "Remove bug.png" }), screen.queryByLabelText("Add images"), screen.queryByText("Paste screenshots")]).toEqual([null, null, null]);
});

/** One change the editor handed on: its text and its images. */
interface Change {
  text: string;
  images: readonly File[];
}

/** Renders the editor holding `text` and `images` as a dialog does: it
 * shows what it hands on, which is written down in order. */
function renderEditor(text: string, images: readonly File[] = [], options: { locked?: boolean } = {}): Change[] {
  const changes: Change[] = [];
  function Holder() {
    const [held, setHeld] = useState<Change>({ text, images });
    return (
      <MarkdownEditor
        id="description"
        value={held.text}
        images={held.images}
        locked={options.locked ?? false}
        hint="Paste screenshots"
        onChange={(value, given) => {
          changes.push({ text: value, images: given });
          setHeld({ text: value, images: given });
        }}
      />
    );
  }
  render(<Holder />, { wrapper: withFactory() });
  return changes;
}

function textBox(): HTMLTextAreaElement {
  return screen.getByRole("textbox");
}

function image(name: string): File {
  return new File([new Uint8Array([1, 2, 3, 4])], name, { type: "image/png" });
}

/** The names of the images shown under the text, in order. */
function thumbnails(): string[] {
  const list = screen.queryByRole("list", { name: "Images to attach" });
  return list ? within(list).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt") ?? "") : [];
}
