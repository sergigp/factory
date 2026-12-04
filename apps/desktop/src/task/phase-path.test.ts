import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { phasePath, stepLabel } from "./phase-path";

it("should list the phases in the order the task entered them", () => {
  const history = [
    entry("created", "backlog", "backlog"),
    entry("started", "backlog", "planning"),
    entry("agent started", "planning", "planning"),
    entry("done", "planning", "ready-to-build"),
    entry("approved", "ready-to-build", "building"),
    entry("gate failed", "building", "building"),
    entry("done", "building", "verification"),
  ];

  expect(phasePath(history)).toEqual([
    { phase: "backlog", pass: 1 },
    { phase: "planning", pass: 1 },
    { phase: "ready-to-build", pass: 1 },
    { phase: "building", pass: 1 },
    { phase: "verification", pass: 1 },
  ]);
});

it("should count the passes of a phase the task came back to", () => {
  const history = [
    entry("created", "backlog", "backlog"),
    entry("started", "backlog", "planning"),
    entry("done", "planning", "ready-to-build"),
    entry("feedback", "ready-to-build", "planning"),
    entry("done", "planning", "ready-to-build"),
    entry("feedback", "ready-to-build", "planning"),
    entry("done", "planning", "ready-to-build"),
    entry("approved", "ready-to-build", "building"),
    entry("plan-gap", "building", "planning"),
  ];

  expect(phasePath(history).map(stepLabel)).toEqual([
    "Backlog",
    "Planning",
    "Ready to build",
    "Planning · 2nd pass",
    "Ready to build · 2nd pass",
    "Planning · 3rd pass",
    "Ready to build · 3rd pass",
    "Building",
    "Planning · 4th pass",
  ]);
});

it("should give only the backlog for a task that never left it", () => {
  expect(phasePath([entry("created", "backlog", "backlog")])).toEqual([{ phase: "backlog", pass: 1 }]);
});

function entry(event: string, from: Phase, to: Phase): HistoryEntry {
  return { at: "2026-12-04T10:00:00Z", event, from, to, note: null };
}
