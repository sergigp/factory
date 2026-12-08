import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { READY, TEST_NOW, WITHOUT_PLAYBOOKS, boardTask, startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { NotStartedSection } from "./NotStartedSection";

it("should start planning a backlog task", async () => {
  seedBacklog();
  const tasks = [await boardTask("archive-done-todos"), await boardTask("colour-output-by-priority")];
  const { asked } = renderInApp(<NotStartedSection tasks={tasks} readiness={READY} />);

  const [first] = screen.getAllByRole("listitem");
  expect(within(first!).getByText("Backlog")).toBeInTheDocument();
  expect(within(first!).getByText("added yesterday")).toBeInTheDocument();
  expect(within(screen.getAllByRole("listitem")[1]!).getByText("added 2 d ago")).toBeInTheDocument();
  await userEvent.click(within(first!).getByRole("button", { name: "Plan" }));

  await waitFor(async () => expect((await boardTask("archive-done-todos")).phase).toEqual("planning"));
  expect([asked.refusals, screen.getByRole("region", { name: "Not started" }).textContent?.includes("backlog")]).toEqual([[], true]);
});

it("should not start planning while the project is not ready", async () => {
  seedBacklog();
  const { asked } = renderInApp(<NotStartedSection tasks={[await boardTask("archive-done-todos")]} readiness={WITHOUT_PLAYBOOKS} />);
  const plan = screen.getByRole("button", { name: "Plan" });

  await userEvent.click(plan);

  expect([plan.hasAttribute("disabled"), plan.title, (await boardTask("archive-done-todos")).phase, asked.refusals]).toEqual([true, "The project is not ready", "backlog", []]);
});

it("should not show a backlog task's cost", async () => {
  seedBacklog();
  renderInApp(<NotStartedSection tasks={[{ ...(await boardTask("archive-done-todos")), cost_usd: 1.5 }]} readiness={READY} />);

  expect(screen.getByRole("listitem")).not.toHaveTextContent("$");
});

/** A new fake at `TEST_NOW` whose todo-cli backlog holds a task added yesterday and one added two days ago. */
function seedBacklog(): void {
  const daysAgo = (days: number) => new Date(TEST_NOW.getTime() - days * 24 * 60 * 60_000).toISOString();
  startNewFake({
    projects: [
      aFakeProject([
        aFakeTask({ slug: "archive-done-todos", number: 1, title: "Archive done todos", phase: "backlog", updated_at: daysAgo(1) }),
        aFakeTask({ slug: "colour-output-by-priority", number: 2, title: "Colour output by priority", phase: "backlog", updated_at: daysAgo(2) }),
      ]),
    ],
    clock: fakeClock(TEST_NOW),
  });
}
