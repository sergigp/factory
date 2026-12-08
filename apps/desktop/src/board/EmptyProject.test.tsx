import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { TEST_NOW, startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { renderInApp } from "../test-support/render-in-app";
import { EmptyProject } from "./EmptyProject";

it("should list who moves a task in each phase", () => {
  seedEmptyDotfiles();
  renderInApp(<EmptyProject project="dotfiles" />, "dotfiles");

  expect(screen.getByRole("heading", { name: "No tasks in dotfiles yet" })).toBeInTheDocument();
  expect(screen.getAllByRole("listitem").map((step) => step.textContent)).toEqual([
    "BacklogYou",
    "PlanningAgent, asks you",
    "Ready to buildYou approve",
    "BuildingAgent",
    "VerificationAgent",
    "PublishingAgent",
    "ReviewThe factory watches; you approve when it needs a person",
    "ReviseAgent",
    "MergingThe factory",
    "ClosedDone",
  ]);
});

it("should open the new task dialog for the first task", async () => {
  seedEmptyDotfiles();
  const { asked } = renderInApp(<EmptyProject project="dotfiles" />, "dotfiles");

  await userEvent.click(screen.getByRole("button", { name: "Add the first task" }));

  expect(asked.dialogs).toEqual([{ name: "new-task" }]);
});

/** A new fake at `TEST_NOW` whose project dotfiles holds no task. */
function seedEmptyDotfiles(): void {
  startNewFake({ projects: [aFakeProject([], { name: "dotfiles", repository: "~/dev/personal/dotfiles" })], clock: fakeClock(TEST_NOW) });
}
