import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { boardTask } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { LogsTab } from "./LogsTab";

it("should list the timeline latest first", async () => {
  renderInApp(<LogsTab task={await boardTask("config-file-support")} />);

  expect(await rows()).toEqual([
    "Stopped for you: the planner has questions.",
    "You answered: Q1.",
    "Stopped for you: the planner has questions.",
    "You started planning.",
    "Task added to the backlog.",
  ]);
});

/** What each row of the timeline says, once it is read. */
async function rows(): Promise<string[]> {
  const list = await screen.findByRole("list", { name: "Timeline" }).catch(() => null);
  return [...(list?.querySelectorAll("li .grow") ?? [])].map((row) => row.textContent ?? "");
}
