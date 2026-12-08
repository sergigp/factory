import { expect, it } from "vitest";
import { filesOf, imageProblem, MAX_IMAGE_BYTES } from "./images";

it("should accept PNG, JPEG, GIF and WebP images up to 10 MiB", () => {
  const files = [
    image("bug.png", "image/png"),
    image("mockup.jpg", "image/jpeg"),
    image("spinner.gif", "image/gif"),
    image("photo.webp", "image/webp"),
    image("largest.png", "image/png", MAX_IMAGE_BYTES),
  ];

  expect(files.map(imageProblem)).toEqual([undefined, undefined, undefined, undefined, undefined]);
});

it("should refuse a file that is not one of those images", () => {
  const files = [image("notes.pdf", "application/pdf"), image("scan.bmp", "image/bmp"), image("untyped", "")];

  expect(files.map(imageProblem)).toEqual([
    "notes.pdf is not a PNG, JPEG, GIF or WebP image",
    "scan.bmp is not a PNG, JPEG, GIF or WebP image",
    "untyped is not a PNG, JPEG, GIF or WebP image",
  ]);
});

it("should refuse an image over 10 MiB", () => {
  expect(imageProblem(image("huge.png", "image/png", MAX_IMAGE_BYTES + 1))).toEqual("huge.png is over 10 MiB");
});

it("should take only the files of a paste or a drop", () => {
  const bug = image("bug.png", "image/png");
  const notes = image("notes.pdf", "application/pdf");
  const transfer = {
    items: [fileItem(bug), { kind: "string", getAsFile: () => undefined }, fileItem(notes)],
  } as unknown as DataTransfer;

  expect([filesOf(transfer), filesOf(undefined)]).toEqual([[bug, notes], []]);
});

function image(name: string, type: string, size = 4): File {
  return new File([new Uint8Array(size)], name, { type });
}

function fileItem(file: File): { kind: string; getAsFile(): File } {
  return { kind: "file", getAsFile: () => file };
}
