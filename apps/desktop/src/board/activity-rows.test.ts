import { expect, it } from "vitest";
import type { ActivityEntry, HistoryDetails, Phase, TimelineEntry } from "../api/factory";
import { ACTIVITY_FILTERS, activityRow, earlierPageBefore, matchesFilter, type ActivityWhat } from "./activity-rows";

const AT = "2026-12-04T12:41:00Z";
const said = (phase: Phase, text: string, tone = "plain") => ({ kind: "text", phase, text, tone });
const entry = (timeline: TimelineEntry, title: string | null = "Dark theme"): ActivityEntry => ({ task: "dark-theme", number: 12, title, entry: timeline });
const history = (event: string, from: Phase, to: Phase, note: string | null = null, details: HistoryDetails | null = null): ActivityEntry =>
  entry({ kind: "history", at: AT, phase: from, event, from, to, note, details });
const inPhase = (event: string, phase: Phase, note: string | null = null, details: HistoryDetails | null = null) => activityRow(history(event, phase, phase, note, details)).what;

it("should say a phase move as where the task went", () => {
  const row = { at: AT, number: 12, title: "Dark theme" };

  expect([
    activityRow(history("done", "planning", "ready-to-build", "checks passed")),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }, null)),
  ]).toEqual([
    { ...row, what: { kind: "move", from: "planning", to: "ready-to-build", note: "waits for you", tone: "plain" } },
    { ...row, title: "dark-theme", what: said("building", "checks passed") },
  ]);
});

it("should say closed and cancelled moves as moves", () => {
  expect([activityRow(history("merged", "merging", "closed")).what, inPhase("closed", "closed"), activityRow(history("cancelled", "planning", "cancelled")).what]).toEqual([
    { kind: "move", from: "merging", to: "closed", note: "merged", tone: "plain" },
    said("closed", "closed"),
    { kind: "move", from: "planning", to: "cancelled", note: "by you", tone: "plain" },
  ]);
});

it("should say a gate, a session and a failed run with their phase", () => {
  expect([
    activityRow(entry({ kind: "gate", at: AT, phase: "verification", passed: true, checks: [] })).what,
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })).what,
    activityRow(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: null, seconds: 120, outcome: "done", usage: null })).what,
    activityRow(entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" })).what,
  ]).toEqual([said("verification", "checks passed"), said("building", "checks failed", "failure"), said("building", "agent started"), said("planning", "run failed", "failure")]);
});

it("should say a reported outcome with its phase", () => {
  expect([inPhase("reported done", "building", "all green"), inPhase("reported plan-gap", "verification", "x".repeat(900))]).toEqual([
    said("building", "agent done"),
    said("verification", "plan gap", "needs"),
  ]);
});

it("should say how a stalled agent ended", () => {
  const stalled = (exit: "ended" | "failed" | "killed" | "timed-out" | null) =>
    inPhase("agent stalled", "building", "the agent exited with status 1 without reporting an outcome; its log is /x", exit === null ? null : { kind: "agent-stalled", exit });

  expect([stalled("failed"), stalled("killed"), stalled("timed-out"), stalled("ended"), stalled(null)]).toEqual([
    said("building", "agent crashed", "failure"),
    said("building", "agent killed", "failure"),
    said("building", "agent timed out", "failure"),
    said("building", "agent stalled", "failure"),
    said("building", "agent stalled", "failure"),
  ]);
});

it("should say what a stop for you waits on", () => {
  const stopped = (on: "questions" | "findings" | "other") => inPhase("needs-human", "publishing", "CI check 'lint' is red", { kind: "waiting", on });

  expect([stopped("questions"), stopped("findings"), stopped("other")]).toEqual([
    said("publishing", "questions for you", "needs"),
    said("publishing", "findings for you", "needs"),
    said("publishing", "stopped for you", "needs"),
  ]);
});

it("should say what a stop for you waits on from its note when it has no details", () => {
  expect([
    inPhase("needs-human", "planning", "2 question(s): factory question list add-due-dates --open"),
    inPhase("needs-human", "verification", "7 finding(s) need a decision: factory finding list board-redesign"),
    inPhase("needs-human", "planning", "the planner has questions"),
  ]).toEqual([said("planning", "questions for you", "needs"), said("verification", "findings for you", "needs"), said("planning", "stopped for you", "needs")]);
});

it("should say other events in a few words", () => {
  expect([
    inPhase("route auto", "review"),
    inPhase("route human", "review", "finding F7 needed a decision"),
    inPhase("answered", "planning", "Q1=a"),
    inPhase("decided", "verification", "F1=fix"),
    inPhase("created", "backlog"),
    inPhase("edited", "backlog"),
    inPhase("rebased", "review", "onto main"),
    inPhase("round cap reached", "revise", "x".repeat(900)),
    inPhase("gate failed", "building", "test"),
    inPhase("worktree missing", "building"),
    inPhase("pull request closed", "review"),
    inPhase("comment r12 done", "revise", "fixed"),
    inPhase("something new", "review", "x"),
  ]).toEqual([
    said("review", "auto-merge"),
    said("review", "needs a person"),
    said("planning", "you answered"),
    said("verification", "you decided"),
    said("backlog", "created"),
    said("backlog", "edited"),
    said("review", "rebased"),
    said("revise", "too many rounds", "needs"),
    said("building", "checks failed", "failure"),
    said("building", "worktree missing", "failure"),
    said("review", "PR closed"),
    said("revise", "comment done"),
    said("review", "something new"),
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
