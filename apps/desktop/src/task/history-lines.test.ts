import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { historyLines } from "./history-lines";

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

function entry(time: string, event: string, from: Phase, to: Phase, note: string | null = null): HistoryEntry {
  return { at: `2026-12-04T${time}Z`, event, from, to, note };
}

function line(time: string, sentence: string, extra: { full?: string | null; log?: string | null } = {}) {
  return { at: `2026-12-04T${time}Z`, sentence, full: null, log: null, ...extra };
}
