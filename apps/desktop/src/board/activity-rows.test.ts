import { expect, it } from "vitest";
import type { ActivityEntry, TimelineEntry } from "../api/factory";
import { ACTIVITY_FILTERS, activityRow, earlierPageBefore, matchesFilter } from "./activity-rows";

const AT = "2026-12-04T12:41:00Z";
const entry = (timeline: TimelineEntry, title: string | null = "Dark theme"): ActivityEntry => ({ task: "dark-theme", number: 12, title, entry: timeline });
const history = (event: string, from: "planning" | "building" | "closed" | "verification" | "revise", to: "planning" | "building" | "closed" | "cancelled" | "ready-to-build" | "verification" | "revise", note: string | null = null): ActivityEntry =>
  entry({ kind: "history", at: AT, phase: from, event, from, to, note });

it("should say moved here for a phase move", () => {
  expect([
    activityRow(history("done", "planning", "ready-to-build", "checks passed")),
    activityRow(history("answered", "planning", "planning", "Q1")),
    activityRow(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: null, outcome: null, usage: null })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })),
    activityRow(entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }, null)),
  ]).toEqual([
    { at: AT, number: 12, title: "Dark theme", text: "Moved here", phase: "ready-to-build" },
    { at: AT, number: 12, title: "Dark theme", text: "You answered", phase: "planning" },
    { at: AT, number: 12, title: "Dark theme", text: "Agent started", phase: "building" },
    { at: AT, number: 12, title: "Dark theme", text: "Checks passed", phase: "building" },
    { at: AT, number: 12, title: "Dark theme", text: "Checks failed", phase: "building" },
    { at: AT, number: 12, title: "Dark theme", text: "Run failed: no playbook", phase: "planning" },
    { at: AT, number: 12, title: "dark-theme", text: "Checks passed", phase: "building" },
  ]);
});

it("should badge closed and cancelled entries with their phase", () => {
  expect([activityRow(history("closed", "closed", "closed")), activityRow(history("cancelled", "planning", "cancelled"))]).toEqual([
    { at: AT, number: 12, title: "Dark theme", text: "Closed", phase: "closed" },
    { at: AT, number: 12, title: "Dark theme", text: "Cancelled", phase: "cancelled" },
  ]);
});

it("should say how many findings need a decision", () => {
  const stopped = (note: string) => activityRow(history("needs-human", "verification", "verification", note)).text;

  expect([stopped("7 finding(s) need a decision: factory finding list board-redesign"), stopped("1 finding(s) need a decision: factory finding list x")]).toEqual([
    "7 findings need your decision",
    "1 finding needs your decision",
  ]);
});

it("should say how many questions wait", () => {
  const stopped = (note: string) => activityRow(history("needs-human", "planning", "planning", note)).text;

  expect([stopped("2 question(s): factory question list add-due-dates --open"), stopped("1 question(s): factory question list x --open")]).toEqual([
    "2 questions for you",
    "1 question for you",
  ]);
});

it("should say stopped for you for another reason", () => {
  expect(activityRow(history("needs-human", "planning", "planning", "the planner has questions")).text).toBe("Stopped for you");
});

it("should never carry a long note", () => {
  const long = "x".repeat(900);

  expect([activityRow(history("reported plan-gap", "verification", "verification", long)).text, activityRow(history("round cap reached", "revise", "revise", long)).text]).toEqual([
    "Found a gap in the plan",
    "Too many rounds: stopped for you",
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
