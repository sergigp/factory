import { expect, it } from "vitest";
import type { AgentSession, Phase, SessionUsage } from "../api/factory";
import { aSession } from "../test-support/fake-task-builder";
import { dollars, phaseUsage, tokenCount, type PhaseUsage } from "./usage";

it("should have no rows if there are no sessions", () => {
  expect(phaseUsage([])).toEqual([]);
});

it("should sum one row per phase in pipeline order, then the total", () => {
  const sessions = [
    paid("review", 60, { cost_usd: 0.5, output_tokens: 1_000, cache_write_tokens: 10 }),
    paid("planning", 300, { cost_usd: 1.25, output_tokens: 20_000, cache_write_tokens: 400 }),
    paid("building", 1_200, { cost_usd: 3, output_tokens: 50_000, cache_write_tokens: 2_000 }),
    paid("planning", 120, { cost_usd: 0.75, output_tokens: 5_000, cache_write_tokens: 100 }),
  ];

  expect(phaseUsage(sessions)).toEqual<PhaseUsage[]>([
    { phase: "planning", seconds: 420, costUsd: 2, outputTokens: 25_000, cacheWriteTokens: 500, withoutCost: 0 },
    { phase: "building", seconds: 1_200, costUsd: 3, outputTokens: 50_000, cacheWriteTokens: 2_000, withoutCost: 0 },
    { phase: "review", seconds: 60, costUsd: 0.5, outputTokens: 1_000, cacheWriteTokens: 10, withoutCost: 0 },
    { phase: "total", seconds: 1_680, costUsd: 5.5, outputTokens: 76_000, cacheWriteTokens: 2_510, withoutCost: 0 },
  ]);
});

it("should count the sessions without usage and add nothing for them", () => {
  const sessions = [
    paid("building", 600, { cost_usd: 2, output_tokens: 3_000, cache_write_tokens: 30 }),
    aSession({ phase: "building", seconds: 300, usage: undefined }),
  ];

  expect(phaseUsage(sessions)).toEqual<PhaseUsage[]>([
    { phase: "building", seconds: 900, costUsd: 2, outputTokens: 3_000, cacheWriteTokens: 30, withoutCost: 1 },
    { phase: "total", seconds: 900, costUsd: 2, outputTokens: 3_000, cacheWriteTokens: 30, withoutCost: 1 },
  ]);
});

it("should leave out the run time of a session still at work", () => {
  const sessions = [aSession({ phase: "verification", ended: undefined, seconds: undefined, outcome: undefined, usage: undefined })];

  expect(phaseUsage(sessions)).toEqual<PhaseUsage[]>([
    { phase: "verification", seconds: 0, costUsd: 0, outputTokens: 0, cacheWriteTokens: 0, withoutCost: 1 },
    { phase: "total", seconds: 0, costUsd: 0, outputTokens: 0, cacheWriteTokens: 0, withoutCost: 1 },
  ]);
});

it("should put the cancelled phase, which is not in the pipeline, after the pipeline phases", () => {
  const sessions = [
    paid("cancelled", 60, { cost_usd: 1, output_tokens: 100, cache_write_tokens: 1 }),
    paid("closed", 30, { cost_usd: 0.25, output_tokens: 50, cache_write_tokens: 2 }),
  ];

  expect(phaseUsage(sessions)).toEqual<PhaseUsage[]>([
    { phase: "closed", seconds: 30, costUsd: 0.25, outputTokens: 50, cacheWriteTokens: 2, withoutCost: 0 },
    { phase: "cancelled", seconds: 60, costUsd: 1, outputTokens: 100, cacheWriteTokens: 1, withoutCost: 0 },
    { phase: "total", seconds: 90, costUsd: 1.25, outputTokens: 150, cacheWriteTokens: 3, withoutCost: 0 },
  ]);
});

it("should have phase rows that add up to the total", () => {
  const sessions = [
    paid("planning", 300, { cost_usd: 1.25, output_tokens: 20_000, cache_write_tokens: 400 }),
    paid("cancelled", 60, { cost_usd: 0.5, output_tokens: 1_000, cache_write_tokens: 10 }),
    aSession({ phase: "building", seconds: 120, usage: undefined }),
    paid("building", 600, { cost_usd: 2, output_tokens: 3_000, cache_write_tokens: 30 }),
  ];

  const rows = phaseUsage(sessions);
  const phases = rows.filter((row) => row.phase !== "total");
  const sum = (amount: (row: PhaseUsage) => number) => phases.reduce((total, row) => total + amount(row), 0);

  expect({
    seconds: sum((row) => row.seconds),
    costUsd: sum((row) => row.costUsd),
    outputTokens: sum((row) => row.outputTokens),
    cacheWriteTokens: sum((row) => row.cacheWriteTokens),
    withoutCost: sum((row) => row.withoutCost),
  }).toEqual({ seconds: 1_080, costUsd: 3.75, outputTokens: 24_000, cacheWriteTokens: 440, withoutCost: 1 });
  expect(rows[rows.length - 1]).toEqual<PhaseUsage>({
    phase: "total",
    seconds: 1_080,
    costUsd: 3.75,
    outputTokens: 24_000,
    cacheWriteTokens: 440,
    withoutCost: 1,
  });
});

it("should say a token count in units, thousands or millions", () => {
  const counts = [0, 512, 999, 1_000, 60_250, 999_949, 1_000_000, 1_250_000, 12_340_000];

  expect(counts.map(tokenCount)).toEqual(["0", "512", "999", "1.0k", "60.3k", "999.9k", "1.0M", "1.3M", "12.3M"]);
});

it("should say a cost in dollars with cents", () => {
  const costs = [0, 0.004, 0.005, 1, 4.234, 123.456];

  expect(costs.map(dollars)).toEqual(["$0.00", "$0.00", "$0.01", "$1.00", "$4.23", "$123.46"]);
});

/** An ended session of `phase` that ran `seconds` and used `usage`. */
function paid(phase: Phase, seconds: number, usage: SessionUsage): AgentSession {
  return aSession({ phase, seconds, usage });
}
