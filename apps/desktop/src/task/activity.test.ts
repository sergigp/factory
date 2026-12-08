import { expect, it } from "vitest";
import type { AgentSession, HistoryEntry, Outcome, Phase } from "../api/factory";
import {
  activityOf,
  actorOf,
  byDay,
  groupFailures,
  isFailed,
  itemText,
  sessionEnding,
  shortText,
  withoutAbsolutePaths,
  type ActivityEntry,
  type HistoryItem,
  type SessionEntry,
} from "./activity";

const NOW = new Date(2026, 11, 4, 16, 0);

it("should merge history and sessions newest first", () => {
  const planning = session("09:10:05", "planning");
  const history = [entry("09:00:00", "created", "backlog", "backlog"), entry("09:10:00", "started", "backlog", "planning"), entry("10:00:00", "approved", "ready-to-build", "building")];

  expect(activityOf(history, [planning], false)).toEqual([
    item("10:00:00", "You approved the plan.", { actor: "you" }),
    sessionItem(planning),
    item("09:10:00", "You started planning.", { actor: "you" }),
    item("09:00:00", "Task added to the backlog.", { actor: "you" }),
  ]);
});

it("should pair a session with the agent events of its run", () => {
  const building = session("15:31:00", "building", { seconds: 1680, outcome: "done" });
  const history = [
    entry("15:31:00.400", "agent started", "building", "building"),
    entry("15:40:00", "agent stalled", "building", "building", "the agent ended with nothing to act on"),
    entry("15:59:00", "reported done", "building", "building", "checks passed"),
    entry("15:59:01", "done", "building", "verification"),
  ];

  expect(activityOf(history, [building], false)).toEqual([item("15:59:01", "Moved to Verification.", { move: { from: "building", to: "verification" } }), sessionItem(building)]);
});

it("should pair sessions of the same second in order", () => {
  const first = session("10:00:03", "building", { log: "logs/first.jsonl" });
  const second = session("10:00:03", "building", { log: "logs/second.jsonl" });
  const history = [entry("10:00:03.100", "agent started", "building", "building"), entry("10:00:03.500", "agent started", "building", "building")];

  expect(activityOf(history, [first, second], false)).toEqual([sessionItem(second), sessionItem(first)]);
});

it("should keep an agent event that has no session", () => {
  const history = [entry("10:00:00", "agent started", "building", "building"), entry("10:20:00", "agent started", "verification", "verification")];
  const verification = session("10:20:00", "verification");

  expect(activityOf(history, [verification], false)).toEqual([sessionItem(verification), item("10:00:00", "An agent started building.", { actor: "agent" })]);
});

it("should keep the reason the task stopped as its own entry", () => {
  const building = session("15:31:00", "building", { ended: "the agent exited with status 1", seconds: 75, outcome: undefined });
  const history = [
    entry("15:31:00", "agent started", "building", "building"),
    entry("15:32:15", "agent stalled", "building", "building", "the agent exited with status 1 without reporting an outcome"),
    entry("15:32:16", "needs-human", "building", "building", "building stopped after 3 failed runs"),
  ];

  expect(activityOf(history, [building], false)).toEqual([
    item("15:32:16", "Stopped for you: building stopped after 3 failed runs."),
    sessionItem(building, { failed: true }),
  ]);
});

it("should say how a session ended", () => {
  const started = new Date(NOW.getTime() - 5 * 60_000).toISOString();
  const ended = (ended: string | undefined, outcome?: Outcome) => sessionEnding(session("10:00:00", "building", { ended, outcome }), false, NOW);

  expect([
    sessionEnding({ ...session("10:00:00", "building", { ended: undefined, outcome: undefined }), at: started }, true, NOW),
    ended("the agent ended", "done"),
    ended("the agent ended", "plan-gap"),
    ended("the agent ended", "needs-human"),
    ended("the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z"),
    ended("the agent exited with status 1"),
    ended("the agent was killed"),
    ended("the agent ran out of time and was stopped"),
    ended("the agent ended"),
    ended(undefined),
  ]).toEqual([
    "running for 5 m",
    "reported done",
    "reported a gap in the plan",
    "stopped for you",
    "stopped at the Claude usage limit",
    "exited with status 1",
    "was killed",
    "ran out of time and was stopped",
    "ended without reporting an outcome",
    "no end recorded",
  ]);
});

it("should mark a session failed if it is over and reported nothing", () => {
  const sessions = [
    session("10:00:00", "building", { ended: "the agent exited with status 1", outcome: undefined, log: "a" }),
    session("10:10:00", "building", { ended: "the agent ended", outcome: "done", log: "b" }),
    session("10:20:00", "building", { ended: "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z", outcome: undefined, log: "c" }),
    session("10:30:00", "building", { ended: undefined, seconds: undefined, outcome: undefined, log: "d" }),
  ];

  expect(activityOf([], sessions, true).map(isFailed)).toEqual([false, false, false, true]);
});

it("should group consecutive failures of the same phase and ending", () => {
  const failures = ["15:31:00", "15:40:00", "15:49:00"].map((time) => failed(time, "building", "the agent exited with status 1"));

  expect(groupFailures([...failures].reverse())).toEqual([
    {
      kind: "failed-group",
      at: failures[2]?.at,
      phase: "building",
      ending: "exited with status 1",
      from: failures[0]?.at,
      to: new Date(Date.parse(failures[2]?.at ?? "") + 60_000).toISOString(),
      sessions: [...failures].reverse(),
    },
  ]);
});

it("should not group failures with a different ending", () => {
  const entries = [failed("15:49:00", "building", "the agent exited with status 1"), failed("15:40:00", "building", "the agent ran out of time and was stopped"), failed("15:31:00", "building", "the agent exited with status 1")];

  expect(groupFailures(entries)).toEqual(entries);
});

it("should not group failures of a different phase", () => {
  const entries = [failed("15:49:00", "building", "the agent exited with status 1"), failed("15:31:00", "planning", "the agent exited with status 1")];

  expect(groupFailures(entries)).toEqual(entries);
});

it("should not group failures with another entry between them", () => {
  const entries = [failed("15:49:00", "building", "the agent exited with status 1"), item("15:45:00", "You answered.", { actor: "you" }), failed("15:31:00", "building", "the agent exited with status 1")];

  expect(groupFailures(entries)).toEqual(entries);
});

it("should not group a single failure", () => {
  const entries = [failed("15:49:00", "building", "the agent exited with status 1"), sessionItem(session("15:31:00", "building"))];

  expect(groupFailures(entries)).toEqual(entries);
});

it("should say who acted", () => {
  const history = [
    entry("10:00:00", "approved", "ready-to-build", "building"),
    entry("10:00:01", "agent stalled", "building", "building"),
    entry("10:00:02", "done", "building", "verification"),
    entry("10:00:03", "rebased", "building", "building"),
  ];

  expect([...activityOf(history, [], false), sessionItem(session("09:00:00", "planning"))].map(actorOf)).toEqual(["factory", "factory", "agent", "you", "agent"]);
});

it("should write the full and short text of each item", () => {
  const at = (hours: number, minutes: number) => new Date(2026, 11, 4, hours, minutes).toISOString();
  const exited = { ended: "the agent exited with status 1", seconds: 60, outcome: undefined };
  const sessions = [at(15, 49), at(15, 40), at(15, 31)].map((start): SessionEntry => sessionItem({ ...session("10:00:00", "building", exited), at: start }, { failed: true }));
  const [group] = groupFailures(sessions);
  const single = sessionItem(session("10:00:00", "building", { ...exited, seconds: 75 }), { failed: true });
  const running = sessionItem({ ...session("10:00:00", "planning", { ended: undefined, seconds: undefined, outcome: undefined }), at: new Date(NOW.getTime() - 5 * 60_000).toISOString() }, { running: true });
  const items = [single, running, group!, item("10:00:00", "You answered.", { actor: "you" })];

  expect([items.map((shown) => itemText(shown, NOW)), items.map((shown) => shortText(shown, NOW))]).toEqual([
    ["Building agent · 1m 15s · exited with status 1", "Planning agent · running for 5 m", "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1", "You answered."],
    ["Building agent · exited with status 1", "Planning agent · running for 5 m", "3 failed attempts in Building", "You answered."],
  ]);
});

it("should drop absolute paths from notes", () => {
  const history = [entry("10:00:00", "needs-human", "building", "building", "cannot read /home/me/todo/plan/x.md")];

  expect([activityOf(history, [], false), withoutAbsolutePaths("see (/tmp/a/b.log) and ~/c/d.md, not a/b")]).toEqual([
    [item("10:00:00", "Stopped for you: cannot read x.md.")],
    "see (b.log) and ~/c/d.md, not a/b",
  ]);
});

it("should take the log a note names out of its sentence", () => {
  const note = "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/t/logs/agents/20261204T153100Z-building.jsonl";

  expect(activityOf([entry("15:32:00", "needs-human", "building", "building", note)], [], false)).toEqual([
    item("15:32:00", "Stopped for you: the agent exited with status 1 without reporting an outcome.", { log: "20261204T153100Z-building.jsonl" }),
  ]);
});

it("should cut a note longer than 140 characters", () => {
  const note = `${"x".repeat(140)}y`;

  expect(activityOf([entry("10:00:00", "feedback", "ready-to-build", "planning", note)], [], false)).toEqual([
    item("10:00:00", `You sent the plan back: ${"x".repeat(140)}….`, { actor: "you", full: `You sent the plan back: ${note}.` }),
  ]);
});

it("should keep a note of 140 characters whole", () => {
  const note = "x".repeat(140);

  expect(activityOf([entry("10:00:00", "feedback", "ready-to-build", "planning", note)], [], false)).toEqual([item("10:00:00", `You sent the plan back: ${note}.`, { actor: "you" })]);
});

it("should split the items by day", () => {
  const at = (day: number, hours: number) => new Date(2026, 11, day, hours, 0).toISOString();
  const today = { ...item("10:00:00", "You answered.", { actor: "you" }), at: at(4, 9) };
  const yesterday = { ...item("10:00:00", "Stopped for you."), at: at(3, 18) };
  const earlier = { ...item("10:00:00", "You started planning.", { actor: "you" }), at: at(3, 9) };
  const older = { ...item("10:00:00", "Task added to the backlog.", { actor: "you" }), at: at(1, 11) };

  expect(byDay([today, yesterday, earlier, older], NOW)).toEqual([
    { heading: "Today", items: [today] },
    { heading: "Yesterday", items: [yesterday, earlier] },
    { heading: "1 Dec", items: [older] },
  ]);
});

function failed(time: string, phase: Phase, ended: string): ActivityEntry {
  return sessionItem(session(time, phase, { ended, seconds: 60, outcome: undefined, log: `logs/${time}-${phase}.jsonl` }), { failed: true });
}

function session(time: string, phase: Phase, extra: Partial<AgentSession> = {}): AgentSession {
  const log = `logs/20261204T${time.replace(/:/g, "")}-${phase}.jsonl`;
  return { at: `2026-12-04T${time}Z`, phase, log, ended: "the agent ended", seconds: 60, outcome: "done", usage: undefined, ...extra };
}

function sessionItem(shown: AgentSession, extra: Partial<SessionEntry> = {}): SessionEntry {
  return { kind: "session", at: shown.at, session: shown, running: false, failed: false, ...extra };
}

function entry(time: string, event: string, from: Phase, to: Phase, note?: string): HistoryEntry {
  return { at: `2026-12-04T${time}Z`, event, from, to, note };
}

function item(time: string, sentence: string, extra: Partial<HistoryItem> = {}): HistoryItem {
  return { kind: "history", at: `2026-12-04T${time}Z`, actor: "factory", sentence, full: undefined, log: undefined, ...extra };
}
