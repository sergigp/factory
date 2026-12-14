import { expect, it } from "vitest";
import type { ActivityEntry, HistoryDetails, Phase, TimelineEntry } from "../api/factory";
import { ACTIVITY_FILTERS, activityRow, earlierPageBefore, matchesFilter, type ActivityWhat } from "./activity-rows";

const AT = "2026-12-04T12:41:00Z";
/** A text row from a sentence whose "[phase]" marks a phase badge. */
const said = (sentence: string, tone = "plain") => ({
  kind: "text",
  parts: sentence.split(/(\[[a-z-]+\])/).filter((part) => part !== "").map((part) => (/^\[[a-z-]+\]$/.test(part) ? { phase: part.slice(1, -1) } : part)),
  tone,
});
const entry = (timeline: TimelineEntry, title: { title?: string } = { title: "Dark theme" }): ActivityEntry => ({ task: "dark-theme", number: 12, ...title, entry: timeline });
const history = (event: string, from: Phase, to: Phase, note?: string, details?: HistoryDetails): ActivityEntry =>
  entry({ kind: "history", at: AT, phase: from, event, from, to, note, details });
const inPhase = (event: string, phase: Phase, note?: string, details?: HistoryDetails) => activityRow(history(event, phase, phase, note, details)).what;

it("should say a phase move as where the task went", () => {
  const row = { at: AT, number: 12, title: "Dark theme" };

  expect([
    activityRow(history("done", "planning", "ready-to-build", "checks passed")),
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] }, {})),
  ]).toEqual([
    { ...row, what: { kind: "move", from: "planning", to: "ready-to-build", note: "waits for you", tone: "plain" } },
    { ...row, title: "dark-theme", what: said("Checks passed on [building]") },
  ]);
});

it("should say closed and cancelled moves as moves", () => {
  expect([activityRow(history("merged", "merging", "closed")).what, inPhase("closed", "closed"), activityRow(history("cancelled", "planning", "cancelled")).what]).toEqual([
    { kind: "move", from: "merging", to: "closed", note: "merged", tone: "plain" },
    said("Closed"),
    { kind: "move", from: "planning", to: "cancelled", note: "by you", tone: "plain" },
  ]);
});

it("should say a gate, a session and a failed run with their phase", () => {
  expect([
    activityRow(entry({ kind: "gate", at: AT, phase: "verification", passed: true, checks: [] })).what,
    activityRow(entry({ kind: "gate", at: AT, phase: "building", passed: false, checks: [] })).what,
    activityRow(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: undefined, seconds: 120, outcome: "done", usage: undefined })).what,
    activityRow(entry({ kind: "run-failed", at: AT, phase: "planning", message: "no playbook" })).what,
  ]).toEqual([said("Checks passed on [verification]"), said("Checks failed on [building]", "failure"), said("Agent started [building]"), said("Couldn't run [planning]", "failure")]);
});

it("should say a reported outcome with its phase", () => {
  expect([inPhase("reported done", "building", "all green"), inPhase("reported plan-gap", "verification", "x".repeat(900))]).toEqual([
    said("Agent finished [building]"),
    said("Found a gap in the plan", "needs"),
  ]);
});

it("should say how a stalled agent ended", () => {
  const stalled = (exit: "ended" | "failed" | "killed" | "timed-out" | undefined) =>
    inPhase("agent stalled", "building", "the agent exited with status 1 without reporting an outcome; its log is /x", exit === undefined ? undefined : { kind: "agent-stalled", exit });

  expect([stalled("failed"), stalled("killed"), stalled("timed-out"), stalled("ended"), stalled(undefined)]).toEqual([
    said("Agent crashed on [building]", "failure"),
    said("Agent was killed on [building]", "failure"),
    said("Agent timed out on [building]", "failure"),
    said("Agent gave up on [building]", "failure"),
    said("Agent gave up on [building]", "failure"),
  ]);
});

it("should say what a stop for you waits on", () => {
  const stopped = (on: "questions" | "findings" | "other") => inPhase("needs-human", "publishing", "CI check 'lint' is red", { kind: "waiting", on });

  expect([stopped("questions"), stopped("findings"), stopped("other")]).toEqual([
    said("Questions for you in [publishing]", "needs"),
    said("Findings to decide in [publishing]", "needs"),
    said("Stopped in [publishing], needs you", "needs"),
  ]);
});

it("should say what a stop for you waits on from its note when it has no details", () => {
  expect([
    inPhase("needs-human", "planning", "2 question(s): factory question list add-due-dates --open"),
    inPhase("needs-human", "verification", "7 finding(s) need a decision: factory finding list board-redesign"),
    inPhase("needs-human", "planning", "the planner has questions"),
  ]).toEqual([said("Questions for you in [planning]", "needs"), said("Findings to decide in [verification]", "needs"), said("Stopped in [planning], needs you", "needs")]);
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
    said("Will merge on its own"),
    said("Needs a person to merge"),
    said("You answered"),
    said("You decided"),
    said("Added to the backlog"),
    said("You edited the request"),
    said("Branch rebased"),
    said("Too many rounds in [revise]", "needs"),
    said("Checks failed on [building]", "failure"),
    said("Worktree missing", "failure"),
    said("Pull request closed"),
    said("Comment done"),
    said("Something new"),
  ]);
});

it("should keep the entries each filter takes", () => {
  const entries = {
    move: history("done", "planning", "ready-to-build"),
    needsHuman: history("needs-human", "planning", "planning", "the planner has questions"),
    planReady: history("done", "planning", "ready-to-build", "checks passed"),
    session: entry({ kind: "session", at: AT, phase: "building", log: "l", ended: undefined, seconds: undefined, outcome: undefined, usage: undefined }),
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

it("should read the earlier page from a millisecond after the oldest time read", () => {
  expect(earlierPageBefore("2026-12-04T12:41:00.250Z")).toBe("2026-12-04T12:41:00.251Z");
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

it("should say an auto build move with its note", () => {
  expect(activityRow(history("auto build", "planning", "building")).what).toEqual({ kind: "move", from: "planning", to: "building", note: "auto build", tone: "plain" });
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
    tone(entry({ kind: "session", at: AT, phase: "building", log: "l", ended: undefined, seconds: undefined, outcome: undefined, usage: undefined })),
    tone(entry({ kind: "gate", at: AT, phase: "building", passed: true, checks: [] })),
  ]).toEqual(["plain", "plain", "plain", "plain"]);
});

function moveNoteOf(what: ActivityWhat) {
  return what.kind === "move" ? what.note : "not a move";
}

function toneOf(what: ActivityWhat) {
  return what.tone;
}
