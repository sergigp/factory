import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { numberedHeading, slugAndBranch, taskHeading } from "./task-heading";

it("should head a task with its title", () => {
  expect(taskHeading(aTask({ title: "Archive done todos", description: "Move finished todos out of the main list." }))).toEqual("Archive done todos");
});

it("should head a task with its description if it has no title", () => {
  expect(taskHeading(aTask({ title: undefined, description: "Move finished todos out of the main list." }))).toEqual("Move finished todos out of the main list.");
});

it("should head a task without trailing punctuation", () => {
  const headings = ["Add due dates,", "Add due dates:", "Add due dates; ", "Add due dates , : ;\n", "Add, due: dates; now.", "Add due dates."].map((description) =>
    taskHeading(aTask({ title: undefined, description })),
  );

  expect(headings).toEqual(["Add due dates", "Add due dates", "Add due dates", "Add due dates", "Add, due: dates; now.", "Add due dates."]);
});

it("should name the branch only if it differs from the slug", () => {
  expect([slugAndBranch("add-due-dates", "add-due-dates"), slugAndBranch("add-due-dates", "feature/due-dates"), slugAndBranch("add-due-dates", undefined)]).toEqual([
    "add-due-dates",
    "add-due-dates · branch feature/due-dates",
    "add-due-dates",
  ]);
});

it("should put the number before the heading", () => {
  expect([
    numberedHeading(aTask({ number: 53, title: "Board redesign" })),
    numberedHeading(aTask({ number: 7, description: "Add a --due flag to the add command, and:" })),
    numberedHeading(aTask({ number: undefined, title: "Board redesign" })),
  ]).toEqual(["#53 Board redesign", "#7 Add a --due flag to the add command, and", "Board redesign"]);
});
