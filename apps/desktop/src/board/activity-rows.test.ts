import { expect, it } from "vitest";
import type { ActivityEntry, TimelineEntry } from "../api/factory";
import { ACTIVITY_FILTERS, activityRow, earlierPageBefore, matchesFilter } from "./activity-rows";

const AT = "2026-12-04T12:41:00Z";
const entry = (timeline: TimelineEntry, title: string | null = "Dark theme"): ActivityEntry => ({ task: "dark-theme", title, entry: timeline });
const history = (event: string, from: "planning" | "building" | "closed", to: "planning" | "building" | "closed" | "cancelled" | "ready-to-build", note: string | null = null): ActivityEntry =>
  entry({ kind: "history", at: AT, phase: from, event, from, to, note });

it("should say what each kind of entry did", () => {
  expect([
    activityRow(history("done", "planning", "ready-to-build", "checks passed")),
    activityRow(history("closed", "closed", "closed")),
    activityRow(history("cancelled", "planning", "cancelled")),
    activityRow(history("answered", "planning", "planning", "Q1")),
    activityRow(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: null, outcome: null, usage: null })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })),
    activityRow(entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }, null)),
  ]).toEqual([
    { at: AT, title: "Dark theme", what: "moved to", phase: "ready-to-build" },
    { at: AT, title: "Dark theme", what: "closed", phase: undefined },
    { at: AT, title: "Dark theme", what: "cancelled", phase: undefined },
    { at: AT, title: "Dark theme", what: "You answered: Q1", phase: "planning" },
    { at: AT, title: "Dark theme", what: "agent started", phase: "building" },
    { at: AT, title: "Dark theme", what: "checks passed in", phase: "building" },
    { at: AT, title: "Dark theme", what: "checks failed in", phase: "building" },
    { at: AT, title: "Dark theme", what: "run failed: no playbook", phase: "planning" },
    { at: AT, title: "dark-theme", what: "checks passed in", phase: "building" },
  ]);
});

it("should keep the entries each filter takes", () => {
  const entries = {
    move: history("done", "planning", "ready-to-build"),
    needsHuman: history("needs-human", "planning", "planning", "the planner has questions"),
    planReady: history("done", "planning", "ready-to-build", "checks passed"),
    session: entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: null, outcome: null, usage: null }),
    gatePassed: entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }),
    gateFailed: entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] }),
    runFailed: entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" }),
    mergeFailed: history("merge failed", "planning", "planning"),
  };
  const kept = (filter: Parameters<typeof matchesFilter>[1]) =>
    Object.entries(entries)
      .filter(([, each]) => matchesFilter(each, filter))
      .map(([name]) => name);

  expect(ACTIVITY_FILTERS.map(({ label }) => label)).toEqual(["All", "Needs you", "Phase moves", "Failures"]);
  expect({
    all: kept("all"),
    "needs-you": kept("needs-you"),
    "phase-moves": kept("phase-moves"),
    failures: kept("failures"),
  }).toEqual({
    all: ["move", "needsHuman", "planReady", "session", "gatePassed", "gateFailed", "runFailed", "mergeFailed"],
    "needs-you": ["move", "needsHuman", "planReady"],
    "phase-moves": ["move", "needsHuman", "planReady", "mergeFailed"],
    failures: ["gateFailed", "runFailed"],
  });
});

it("should read the earlier page from a millisecond after the oldest entry", () => {
  expect(earlierPageBefore(entry({ kind: "run-failed", at: "2026-12-04T12:41:00.250Z", phase: "planning", message: "x" }))).toBe("2026-12-04T12:41:00.251Z");
});
