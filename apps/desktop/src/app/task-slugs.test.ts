import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { slugWithSuffix, takenSlug } from "./task-slugs";

it("should read the taken name from an already-exists refusal", () => {
  const errors = [
    new Refusal("task 'add-due-dates' already exists", "already-exists"),
    new Refusal("task 'add-due-dates' already exists"),
    new Refusal("pull request not merged", "pull-request-not-merged"),
    new Error("task 'add-due-dates' already exists"),
  ];

  expect(errors.map(takenSlug)).toEqual(["add-due-dates", undefined, undefined, undefined]);
});

it("should suffix a name", () => {
  expect(slugWithSuffix("add-due-dates", 2)).toEqual("add-due-dates-2");
});

it("should drop whole words to keep a suffixed name within 50 characters", () => {
  const long = "aaaaaaaaaa-bbbbbbbbbb-cccccccccc-dddddddddd-eeeeee";

  expect([slugWithSuffix(long, 2), slugWithSuffix(`${"a".repeat(44)}-bb-cc`, 20), slugWithSuffix("a".repeat(50), 2)]).toEqual([
    "aaaaaaaaaa-bbbbbbbbbb-cccccccccc-dddddddddd-2",
    `${"a".repeat(44)}-bb-20`,
    `${"a".repeat(48)}-2`,
  ]);
});
