import { expect, it } from "vitest";
import type { ArchivedTask } from "../api/factory";
import { archiveGroups, archivedHeading, outcomeText } from "./archive-groups";

/** Wednesday 9 December 2026, noon. */
const NOW = new Date(2026, 11, 9, 12, 0);

it("should group the last two weeks by day and older tasks by month", () => {
  const tasks = [closedOn("a", 2026, 12, 6), closedOn("b", 2026, 12, 6), closedOn("c", 2026, 12, 2), closedOn("d", 2026, 11, 26), closedOn("e", 2026, 11, 25), closedOn("f", 2026, 10, 3)];

  const groups = archiveGroups(tasks, NOW);

  expect(groups.map((group) => [group.heading, group.tasks.map((task) => task.slug)])).toEqual([
    ["Sun, Dec 6th", ["a", "b"]],
    ["Wed, Dec 2nd", ["c"]],
    ["Thu, Nov 26th", ["d"]],
    ["November", ["e"]],
    ["October", ["f"]],
  ]);
});

it("should total the cost of each group", () => {
  const tasks = [
    { ...closedOn("a", 2026, 12, 6), cost_usd: 31.2 },
    { ...closedOn("b", 2026, 11, 2), cost_usd: 18.75 },
    { ...closedOn("c", 2026, 11, 1), cost_usd: 6.3 },
  ];

  expect(archiveGroups(tasks, NOW).map((group) => group.costUsd)).toEqual([31.2, 25.05]);
});

it("should name a month of this year without its year", () => {
  const groups = archiveGroups([closedOn("autumn", 2026, 10, 3)], NOW);

  expect(groups.map((group) => group.heading)).toEqual(["October"]);
});

it("should name a month of another year with its year", () => {
  const groups = archiveGroups([closedOn("old", 2025, 3, 14)], NOW);

  expect(groups.map((group) => group.heading)).toEqual(["March 2025"]);
});

it("should say how a task ended", () => {
  expect([outcomeText("merged"), outcomeText("cancelled"), outcomeText("closed")]).toEqual(["✓ Merged", "✕ Cancelled", "✕ PR closed"]);
});

it("should say an outcome the app does not know as unknown", () => {
  expect(outcomeText("unknown")).toEqual("Unknown");
});

it("should head a row with its title, or its request", () => {
  const task = closedOn("pin", 2026, 12, 8);

  expect([archivedHeading({ ...task, number: 12, title: "Pin todos" }), archivedHeading({ ...task, description: "Pin it, " })]).toEqual(["Pin todos", "Pin it"]);
});

function closedOn(slug: string, year: number, month: number, day: number): ArchivedTask {
  return {
    slug,
    number: undefined,
    title: undefined,
    description: slug,
    outcome: "merged",
    pull_request_url: undefined,
    closed_at: new Date(year, month - 1, day, 10, 0).toISOString(),
    cost_usd: 0,
    agent_seconds: 0,
  };
}
