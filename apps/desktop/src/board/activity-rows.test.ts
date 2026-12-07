import { expect, it } from "vitest";
import type { ActivityEntry, Phase, TimelineEntry } from "../api/factory";
import { ACTIVITY_FILTERS, activityRow, earlierPageBefore, matchesFilter, type ActivityWhat } from "./activity-rows";

const AT = "2026-12-04T12:41:00Z";
const said = (text: string, tone = "plain", phase: unknown = expect.any(String)) => ({ kind: "text", phase, text, tone });
const entry = (timeline: TimelineEntry, title: string | null = "Dark theme"): ActivityEntry => ({ task: "dark-theme", number: 12, title, entry: timeline });
const history = (event: string, from: Phase, to: Phase, note: string | null = null): ActivityEntry =>
  entry({ kind: "history", at: AT, phase: from, event, from, to, note });

it("should say a phase move as where the task went", () => {
  const row = { at: AT, number: 12, title: "Dark theme" };

  expect([
    activityRow(history("done", "planning", "ready-to-build", "checks passed")),
    activityRow(history("answered", "planning", "planning", "Q1")),
    activityRow(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: null, outcome: null, usage: null })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })),
    activityRow(entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" })),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }, null)),
  ]).toEqual([
    { ...row, what: { kind: "move", from: "planning", to: "ready-to-build", note: "waits for you", tone: "plain" } },
    { ...row, what: said("You answered") },
    { ...row, what: said("Agent started") },
    { ...row, what: said("Checks passed") },
    { ...row, what: said("Checks failed", "failure") },
    { ...row, what: said("Run failed: no playbook", "failure") },
    { ...row, title: "dark-theme", what: said("Checks passed") },
  ]);
});

it("should say closed and cancelled moves as moves", () => {
  const row = { at: AT, number: 12, title: "Dark theme" };

  expect([activityRow(history("merged", "merging", "closed")), activityRow(history("closed", "closed", "closed")), activityRow(history("cancelled", "planning", "cancelled"))]).toEqual([
    { ...row, what: { kind: "move", from: "merging", to: "closed", note: "merged", tone: "plain" } },
    { ...row, what: said("Closed") },
    { ...row, what: { kind: "move", from: "planning", to: "cancelled", note: "by you", tone: "plain" } },
  ]);
});

it("should say how many findings need a decision", () => {
  const stopped = (note: string) => activityRow(history("needs-human", "verification", "verification", note)).what;

  expect([stopped("7 finding(s) need a decision: factory finding list board-redesign"), stopped("1 finding(s) need a decision: factory finding list x")]).toEqual([
    said("7 findings need your decision", "needs"),
    said("1 finding needs your decision", "needs"),
  ]);
});

it("should say how many questions wait", () => {
  const stopped = (note: string) => activityRow(history("needs-human", "planning", "planning", note)).what;

  expect([stopped("2 question(s): factory question list add-due-dates --open"), stopped("1 question(s): factory question list x --open")]).toEqual([
    said("2 questions for you", "needs"),
    said("1 question for you", "needs"),
  ]);
});

it("should say stopped for you for another reason", () => {
  expect(activityRow(history("needs-human", "planning", "planning", "the planner has questions")).what).toEqual(said("Stopped for you", "needs"));
});

it("should never carry a long note", () => {
  const long = "x".repeat(900);

  expect([activityRow(history("reported plan-gap", "verification", "verification", long)).what, activityRow(history("round cap reached", "revise", "revise", long)).what]).toEqual([
    said("Found a gap in the plan", "needs"),
    said("Too many rounds: stopped for you", "needs"),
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

it("should note a merge, a move by you, a plan waiting for you and a queued move", () => {
  const note = (event: string, from: Phase, to: Phase) => moveNoteOf(activityRow(history(event, from, to)).what);

  expect([
    note("merged", "merging", "closed"),
    note("merged outside", "review", "closed"),
    note("approved", "ready-to-build", "building"),
    note("started", "backlog", "planning"),
    note("feedback", "ready-to-build", "planning"),
    note("closed", "review", "closed"),
    note("cancelled", "planning", "cancelled"),
    note("done", "planning", "ready-to-build"),
    note("done", "ready-to-build", "building"),
    note("done", "building", "verification"),
    note("done", "verification", "publishing"),
  ]).toEqual(["merged", "merged", "by you", "by you", "by you", "by you", "by you", "waits for you", "queued", "queued", "queued"]);
});

it("should note a failed merge in red", () => {
  expect(activityRow(history("merge failed", "merging", "review")).what).toEqual({ kind: "move", from: "merging", to: "review", note: "merge failed", tone: "failure" });
});

it("should leave a move without a note", () => {
  expect([moveNoteOf(activityRow(history("revise", "review", "revise")).what), moveNoteOf(activityRow(history("done", "publishing", "review")).what)]).toEqual([undefined, undefined]);
});

it("should tone what left a task waiting amber and failures red", () => {
  const tone = (activity: ActivityEntry) => toneOf(activityRow(activity).what);

  expect([
    tone(history("needs-human", "planning", "planning")),
    tone(history("round cap reached", "building", "building")),
    tone(history("reported plan-gap", "verification", "verification")),
    tone(history("gate failed", "building", "building")),
    tone(history("merge failed", "merging", "review")),
    tone(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })),
    tone(entry({ kind: "run-failed", at: AT, phase: "planning", message: "x" })),
  ]).toEqual(["needs", "needs", "needs", "failure", "failure", "failure", "failure"]);
});

it("should tone other events plain", () => {
  const tone = (activity: ActivityEntry) => toneOf(activityRow(activity).what);

  expect([
    tone(history("answered", "planning", "planning")),
    tone(history("plan-gap", "planning", "planning")),
    tone(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: null, outcome: null, usage: null })),
    tone(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] })),
  ]).toEqual(["plain", "plain", "plain", "plain"]);
});

function moveNoteOf(what: ActivityWhat) {
  return what.kind === "move" ? what.note : "not a move";
}

function toneOf(what: ActivityWhat) {
  return what.tone;
}
