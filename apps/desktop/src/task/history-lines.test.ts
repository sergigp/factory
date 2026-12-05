import { expect, it } from "vitest";
import type { AgentSession, HistoryEntry, Phase } from "../api/factory";
import { type HistoryLine, historyLines } from "./history-lines";

it("should drop the note of a move that repeats the report before it", () => {
  const history = [
    entry("10:00:00", "reported done", "building", "building", "checks passed"),
    entry("10:00:01", "done", "building", "verification", "checks passed"),
    entry("10:05:00", "reported plan-gap", "verification", "verification", "the plan never says what overdue means"),
    entry("10:05:01", "plan-gap", "verification", "planning", "the plan never says what overdue means"),
  ];

  expect(historyLines(history, [])).toEqual([
    line("10:00:00", "The agent said it is done: checks passed."),
    line("10:00:01", "Moved to Verification."),
    line("10:05:00", "The agent found a gap in the plan: the plan never says what overdue means."),
    line("10:05:01", "Back to Planning for a gap in the plan."),
  ]);
});

it("should keep the note of a move that says something else", () => {
  const history = [
    entry("10:00:00", "reported done", "planning", "planning", "plan written"),
    entry("10:00:01", "done", "planning", "ready-to-build", "checks passed"),
    entry("10:10:00", "feedback", "ready-to-build", "planning", "checks passed"),
  ];

  expect(historyLines(history, [])).toEqual([
    line("10:00:00", "The agent said it is done: plan written."),
    line("10:00:01", "Moved to Ready to build: checks passed."),
    line("10:10:00", "You sent the plan back: checks passed."),
  ]);
});

it("should cut a note longer than 140 characters", () => {
  const note = `${"x".repeat(140)}y`;

  expect(historyLines([entry("10:00:00", "feedback", "ready-to-build", "planning", note)], [])).toEqual([
    line("10:00:00", `You sent the plan back: ${"x".repeat(140)}….`, { full: `You sent the plan back: ${note}.` }),
  ]);
});

it("should keep a note of 140 characters whole", () => {
  const note = "x".repeat(140);

  expect(historyLines([entry("10:00:00", "feedback", "ready-to-build", "planning", note)], [])).toEqual([
    line("10:00:00", `You sent the plan back: ${note}.`),
  ]);
});

it("should link an agent start to the session it started", () => {
  const history = [
    entry("10:00:03.400", "agent started", "building", "building"),
    entry("10:20:00.100", "agent started", "verification", "verification"),
  ];
  const sessions = [session("10:00:03", "building"), session("10:20:00", "verification")];

  expect(historyLines(history, sessions)).toEqual([
    line("10:00:03.400", "An agent started building.", { log: "logs/20261204T100003-building.jsonl" }),
    line("10:20:00.100", "An agent started verification.", { log: "logs/20261204T102000-verification.jsonl" }),
  ]);
});

it("should link no session if none started after the previous agent start", () => {
  const history = [
    entry("10:00:03.400", "agent started", "building", "building"),
    entry("10:20:00.100", "agent started", "building", "building"),
  ];
  const sessions = [session("10:00:03", "building"), session("10:20:00", "verification")];

  expect(historyLines(history, sessions)).toEqual([
    line("10:00:03.400", "An agent started building.", { log: "logs/20261204T100003-building.jsonl" }),
    line("10:20:00.100", "An agent started building."),
  ]);
});

function session(time: string, phase: Phase): AgentSession {
  const log = `logs/20261204T${time.replace(/:/g, "")}-${phase}.jsonl`;
  return { at: `2026-12-04T${time}Z`, phase, log, ended: "the agent ended", seconds: 60, outcome: "done", usage: null };
}

function entry(time: string, event: string, from: Phase, to: Phase, note: string | null = null): HistoryEntry {
  return { at: `2026-12-04T${time}Z`, event, from, to, note };
}

function line(time: string, sentence: string, extra: { full?: string | null; log?: string | null } = {}): HistoryLine {
  return { at: `2026-12-04T${time}Z`, sentence, full: null, log: null, ...extra };
}
