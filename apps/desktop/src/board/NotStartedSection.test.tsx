import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { READY, WITHOUT_PLAYBOOKS, boardTask } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { NotStartedSection } from "./NotStartedSection";

it("should start planning a backlog task", async () => {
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
  const { asked } = renderInApp(<NotStartedSection tasks={[await boardTask("archive-done-todos")]} readiness={WITHOUT_PLAYBOOKS} />);
  const plan = screen.getByRole("button", { name: "Plan" });

  await userEvent.click(plan);

  expect([plan.hasAttribute("disabled"), plan.title, (await boardTask("archive-done-todos")).phase, asked.refusals]).toEqual([true, "The project is not ready", "backlog", []]);
});

it("should not show a backlog task's cost", async () => {
  renderInApp(<NotStartedSection tasks={[{ ...(await boardTask("archive-done-todos")), cost_usd: 1.5 }]} readiness={READY} />);

  expect(screen.getByRole("listitem")).not.toHaveTextContent("$");
});
