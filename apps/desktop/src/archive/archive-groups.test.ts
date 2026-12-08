import { expect, it } from "vitest";
import type { ArchivedTask } from "../api/factory";
import { archiveGroups, archivedHeading, closedDate, outcomeText } from "./archive-groups";

/** Wednesday 9 December 2026, noon. */
const NOW = new Date(2026, 11, 9, 12, 0);

it("should group by yesterday, this week, last week and month", () => {
  const tasks = [closedOn("a", 2026, 12, 8), closedOn("b", 2026, 12, 7), closedOn("c", 2026, 12, 2), closedOn("d", 2026, 10, 20), closedOn("e", 2026, 10, 3)];

  const groups = archiveGroups(tasks, NOW);

  expect(groups.map((group) => [group.heading, group.tasks.map((task) => task.slug)])).toEqual([
    ["Yesterday", ["a"]],
    ["This week", ["b"]],
    ["Last week", ["c"]],
    ["October", ["d", "e"]],
  ]);
});

it("should put yesterday in its own group on a monday", () => {
  const groups = archiveGroups([closedOn("sunday", 2026, 12, 6), closedOn("friday", 2026, 12, 4)], new Date(2026, 11, 7, 12, 0));

  expect(groups.map((group) => [group.heading, group.tasks.map((task) => task.slug)])).toEqual([
    ["Yesterday", ["sunday"]],
    ["Last week", ["friday"]],
  ]);
});

it("should leave out this week if only yesterday is in it", () => {
  const groups = archiveGroups([closedOn("monday", 2026, 12, 7)], new Date(2026, 11, 8, 12, 0));

  expect(groups.map((group) => [group.heading, group.tasks.map((task) => task.slug)])).toEqual([["Yesterday", ["monday"]]]);
});

it("should start the week on monday", () => {
  const tasks = [closedOn("monday", 2026, 12, 7), closedOn("sunday", 2026, 12, 6), closedOn("last-monday", 2026, 11, 30), closedOn("before", 2026, 11, 29)];

  const groups = archiveGroups(tasks, NOW);

  expect(groups.map((group) => [group.heading, group.tasks.map((task) => task.slug)])).toEqual([
    ["This week", ["monday"]],
    ["Last week", ["sunday", "last-monday"]],
    ["November", ["before"]],
  ]);
});

it("should total the cost of each group", () => {
  const tasks = [
    { ...closedOn("a", 2026, 12, 8), cost_usd: 31.2 },
    { ...closedOn("b", 2026, 12, 2), cost_usd: 18.75 },
    { ...closedOn("c", 2026, 12, 1), cost_usd: 6.3 },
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

it("should head a row with its number and title, or its request", () => {
  const task = closedOn("pin", 2026, 12, 8);

  expect([archivedHeading({ ...task, number: 12, title: "Pin todos" }), archivedHeading({ ...task, description: "Pin it, " })]).toEqual(["#12 Pin todos", "Pin it"]);
});

it("should date a row of this week or last with its weekday", () => {
  const rows = [closedOn("a", 2026, 12, 8), closedOn("b", 2026, 11, 30), closedOn("c", 2026, 11, 29)];

  expect(rows.map((task) => closedDate(task.closed_at, NOW))).toEqual(["Tue 8 Dec", "Mon 30 Nov", "29 Nov"]);
});

it("should date a row of yesterday with its weekday", () => {
  expect(closedDate(closedOn("a", 2026, 12, 6).closed_at, new Date(2026, 11, 7, 12, 0))).toEqual("Sun 6 Dec");
});

it("should date a task with its year only when it is not this year's", () => {
  expect([closedDate(closedOn("a", 2026, 11, 28).closed_at, NOW), closedDate(closedOn("b", 2025, 11, 4).closed_at, NOW)]).toEqual(["28 Nov", "4 Nov 2025"]);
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
