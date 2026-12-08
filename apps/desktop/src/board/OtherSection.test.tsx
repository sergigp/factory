import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { TEST_NOW, boardProject, startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { boardSections } from "./board-sections";
import { OtherSection } from "./OtherSection";

it("should show a task in a phase the app does not know with its title and phase, and open it, offering no move", async () => {
  startNewFake({
    projects: [aFakeProject([aFakeTask({ slug: "triaged", number: 4, title: "Triaged by a newer server", phase: "unknown", waits_on: "human", blocked: "1 question(s) for you" })])],
    clock: fakeClock(TEST_NOW),
  });
  const project = await boardProject("todo-cli");
  const { asked } = renderInApp(<OtherSection tasks={boardSections(project.tasks, "todo-cli", undefined, TEST_NOW).other} />);

  const section = screen.getByRole("region", { name: "Other" });
  const row = within(section).getByRole("listitem");
  await userEvent.click(within(row).getByRole("button", { name: "#4 Triaged by a newer server" }));

  expect([
    within(row).getByText("Unknown").className,
    within(row).getAllByRole("button").map((button) => button.textContent),
    section.querySelector(".hint")?.textContent,
    asked.routes,
  ]).toEqual([
    "badge badge-phase badge-unknown",
    ["#4 Triaged by a newer server"],
    "in a state this app does not know",
    [{ name: "task", slug: "triaged" }],
  ]);
});

it("should show nothing when no task is in a phase the app does not know", () => {
  startNewFake({ projects: [aFakeProject()], clock: fakeClock(TEST_NOW) });
  const { container } = renderInApp(<OtherSection tasks={[]} />);

  expect(container.innerHTML).toEqual("");
});
