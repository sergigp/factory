import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { phaseDuration, phaseTimes } from "./phase-times";

const START = Date.parse("2026-12-01T00:00:00Z");
const at = (minutes: number) => new Date(START + minutes * 60_000);

it("should sum each stay in a phase", () => {
  const history = [
    entry(0, "backlog", "backlog"),
    entry(1440, "backlog", "planning"),
    entry(1460, "planning", "ready-to-build"),
    entry(1470, "ready-to-build", "planning"),
  ];

  expect(phaseTimes(history, "planning", at(1476))).toEqual([
    { phase: "backlog", seconds: 86400, state: "done" },
    { phase: "planning", seconds: 26 * 60, state: "current" },
    { phase: "ready-to-build", seconds: 600, state: "done" },
    { phase: "building", seconds: undefined, state: "upcoming" },
    { phase: "verification", seconds: undefined, state: "upcoming" },
    { phase: "publishing", seconds: undefined, state: "upcoming" },
  ]);
});

it("should list review revise and merging only once entered", () => {
  const history = [entry(0, "publishing", "review"), entry(1, "review", "merging"), entry(2, "merging", "closed")];

  expect(phaseTimes(history, "closed", at(3)).map((time) => time.phase)).toEqual([
    "publishing",
    "review",
    "merging",
    "closed",
  ]);
});

it("should say durations in days hours and minutes", () => {
  expect([30, 86400, 26 * 60, 4320, 2 * 86400 + 3 * 3600].map(phaseDuration)).toEqual(["<1 m", "1 d", "26 m", "1 h 12 m", "2 d 3 h"]);
});

function entry(minutes: number, from: Phase, to: Phase): HistoryEntry {
  return { at: at(minutes).toISOString(), event: "done", from, to, note: undefined };
}

it("should list an ended task's phases as done with its end date", () => {
  const history = [move("2026-12-07T10:00:00Z", "backlog", "planning"), move("2026-12-07T10:10:00Z", "planning", "closed")];

  const times = phaseTimes([move("2026-12-07T09:00:00Z", "backlog", "backlog"), ...history], "closed", new Date("2026-12-09T00:00:00Z"));

  expect(times).toEqual([
    { phase: "backlog", seconds: 3600, state: "done" },
    { phase: "planning", seconds: 600, state: "done" },
    { phase: "closed", seconds: undefined, state: "done", reachedAt: "2026-12-07T10:10:00Z" },
  ]);
});

it("should leave out phases a cancelled task never reached", () => {
  const history = [move("2026-12-07T09:00:00Z", "backlog", "backlog"), move("2026-12-07T10:00:00Z", "backlog", "cancelled")];

  const times = phaseTimes(history, "cancelled", new Date("2026-12-09T00:00:00Z"));

  expect(times.map((time) => time.phase)).toEqual(["backlog", "cancelled"]);
});

function move(at: string, from: Phase, to: Phase): HistoryEntry {
  return { at, event: "moved", from, to };
}
