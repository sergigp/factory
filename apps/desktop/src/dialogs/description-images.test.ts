import { expect, it } from "vitest";
import { imageName, insertReferences, referencedImages, textForNaming, withMissingReferences, withoutReferences, withoutStoredNumber, withStoredNames } from "./description-images";

it("should name an image file-safe by its media type", () => {
  const files = [image("My Mockup (v2).JPEG", "image/jpeg"), image("!!!.png"), image(`${"a".repeat(60)}.png`)];

  expect(files.map((file) => imageName(file, []))).toEqual(["my-mockup-v2.jpg", "image.png", `${"a".repeat(40)}.png`]);
});

it("should number a name already taken", () => {
  expect(imageName(image("image.png"), ["image.png", "image-2.png"])).toEqual("image-3.png");
});

it("should insert references on lines of their own at the cursor", () => {
  const edits = [
    insertReferences({ text: "abcd", start: 2, end: 2 }, ["x.png"]),
    insertReferences({ text: "ab\ncd", start: 3, end: 3 }, ["x.png"]),
    insertReferences({ text: "", start: 0, end: 0 }, ["x.png"]),
    insertReferences({ text: "ab", start: 2, end: 2 }, ["x.png", "y.jpg"]),
  ];

  expect(edits).toEqual([
    { text: "ab\n![x](x.png)\ncd", start: 15, end: 15 },
    { text: "ab\n![x](x.png)\ncd", start: 15, end: 15 },
    { text: "![x](x.png)\n", start: 12, end: 12 },
    { text: "ab\n![x](x.png)\n![y](y.jpg)\n", start: 27, end: 27 },
  ]);
});

it("should list referenced images once in order of first reference", () => {
  const images = [image("a.png"), image("b.png"), image("unused.png")];

  const referenced = referencedImages("![b](b.png) ![gone](gone.png)\n![a](a.png)\n![again](b.png)", images);

  expect(referenced.map((file) => file.name)).toEqual(["b.png", "a.png"]);
});

it("should remove every reference to an image and the lines left blank", () => {
  const text = "See:\n![a](a.png)\n\nand ![again](a.png) here ![b](b.png)\n  ![a](a.png)  \n";

  expect(withoutReferences(text, "a.png")).toEqual("See:\n\nand  here ![b](b.png)\n");
});

it("should append a reference for each image not referenced", () => {
  expect([
    withMissingReferences("Sync.\n", ["01-a.png", "02-b.png"]),
    withMissingReferences("![a](01-a.png)", ["01-a.png"]),
    withMissingReferences("", ["01-a.png"]),
  ]).toEqual(["Sync.\n\n![01-a](01-a.png)\n![02-b](02-b.png)", "![a](01-a.png)", "![01-a](01-a.png)"]);
});

it("should point references at stored names and keep their alt text", () => {
  const stored = new Map([
    ["a.png", "01-a.png"],
    ["01-a.png", "02-01-a.png"],
  ]);

  expect(withStoredNames("![The board](a.png) ![x](01-a.png)\n![again](a.png) a.png ![y](other.png)", stored)).toEqual(
    "![The board](01-a.png) ![x](02-01-a.png)\n![again](01-a.png) a.png ![y](other.png)",
  );
});

it("should drop the factory's number from a stored image's name", () => {
  expect(["01-sketch.png", "12-a-b.png", "sketch.png", "1-sketch.png"].map(withoutStoredNumber)).toEqual(["sketch.png", "a-b.png", "sketch.png", "1-sketch.png"]);
});

it("should leave image references out of the text a task is named from", () => {
  expect([
    textForNaming("See:\n![a](a.png)\n![b](b.png)\nand ![x](https://x.test/a.png)", ["a.png", "b.png"]),
    textForNaming("![a](a.png)\n![b](b.png)\n", ["a.png", "b.png"]),
  ]).toEqual(["See:\nand ![x](https://x.test/a.png)", "![a](a.png)\n![b](b.png)\n"]);
});

function image(name: string, type = "image/png"): File {
  return new File([new Uint8Array([1])], name, { type });
}
