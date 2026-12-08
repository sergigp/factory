import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { phaseEnteredAt } from "./phase-entered-at";

it("should find when the task entered its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at("2026-12-01T10:00:00Z", entry("started", "backlog", "planning")),
    at(
      "2026-12-01T10:20:00Z",
      entry("needs-human", "planning", "planning", "the planner has questions"),
    ),
    at("2026-12-01T10:30:00Z", entry("answered", "planning", "planning", "Q1")),
  ];

  expect(phaseEnteredAt(history, "planning")).toEqual("2026-12-01T10:00:00Z");
});

it("should find the latest entry if the task came back to its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at("2026-12-01T10:00:00Z", entry("started", "backlog", "planning")),
    at(
      "2026-12-01T10:40:00Z",
      entry("done", "planning", "ready-to-build", "checks passed"),
    ),
    at(
      "2026-12-01T11:20:00Z",
      entry(
        "feedback",
        "ready-to-build",
        "planning",
        "Accept words like tomorrow",
      ),
    ),
  ];

  expect(phaseEnteredAt(history, "planning")).toEqual("2026-12-01T11:20:00Z");
});

it("should take the creation for a task in the backlog", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
  ];

  expect(phaseEnteredAt(history, "backlog")).toEqual("2026-12-01T09:00:00Z");
});

it("should find nothing if no entry moved the task into its phase", () => {
  const history = [
    at("2026-12-01T09:00:00Z", entry("created", "backlog", "backlog")),
    at(
      "2026-12-01T10:00:00Z",
      entry("agent started", "publishing", "publishing"),
    ),
  ];

  expect(phaseEnteredAt(history, "publishing")).toEqual(undefined);
});

function entry(
  event: string,
  from: Phase,
  to: Phase,
  note?: string,
): HistoryEntry {
  return { at: "2026-12-01T10:00:00+00:00", event, from, to, note };
}

function at(when: string, history: HistoryEntry): HistoryEntry {
  return { ...history, at: when };
}
