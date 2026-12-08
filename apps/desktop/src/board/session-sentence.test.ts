import { expect, it } from "vitest";
import type { AgentSession } from "../api/factory";
import { sessionSentence } from "./session-sentence";

const NOW = new Date("2026-12-04T12:00:00Z");

it("should say how a session ended and what it reported", () => {
  const said = [
    sessionSentence(
      session({ ended: "the agent exited with status 1", seconds: 75 }),
      false,
      NOW,
    ),
    sessionSentence(
      session({
        phase: "planning",
        ended: "the agent ended",
        seconds: 600,
        outcome: "done",
      }),
      false,
      NOW,
    ),
    sessionSentence(
      session({ ended: "the agent ended", seconds: 59, outcome: "plan-gap" }),
      false,
      NOW,
    ),
    sessionSentence(
      session({
        phase: "verification",
        ended: "the agent ended",
        seconds: 61,
        outcome: "needs-human",
      }),
      false,
      NOW,
    ),
    sessionSentence(session({}), true, NOW),
    sessionSentence(session({}), false, NOW),
  ];

  expect(said).toEqual([
    "Building agent: the agent exited with status 1, 1m 15s, reported nothing",
    "Planning agent: the agent ended, 10m 0s, reported done",
    "Building agent: the agent ended, 0m 59s, reported a gap in the plan",
    "Verification agent: the agent ended, 1m 1s, stopped for you",
    "Building agent: running for 48 h 10 m",
    "Building agent: no end recorded, reported nothing",
  ]);
});

it("should say a running session is running for its elapsed time", () => {
  expect(
    sessionSentence(session({ at: "2026-12-04T11:55:00+00:00" }), true, NOW),
  ).toEqual("Building agent: running for 5 m");
});

it("should say a session of a phase and an outcome the app does not know as unknown", () => {
  expect(sessionSentence(session({ phase: "unknown", ended: "the agent ended", seconds: 59, outcome: "unknown" }), false, NOW)).toEqual(
    "Unknown agent: the agent ended, 0m 59s, reported an outcome the app does not know",
  );
});

function session(overrides: Partial<AgentSession>): AgentSession {
  return {
    at: "2026-12-02T11:50:00+00:00",
    phase: "building",
    log: "20261202T115000Z-building.jsonl",
    ended: undefined,
    seconds: undefined,
    outcome: undefined,
    usage: undefined,
    ...overrides,
  };
}
