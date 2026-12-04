import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { phasePath } from "./phase-path";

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

function entry(event: string, from: Phase, to: Phase): HistoryEntry {
  return { at: "2026-12-04T10:00:00Z", event, from, to, note: null };
}
