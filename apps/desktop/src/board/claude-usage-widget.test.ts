import { expect, it } from "vitest";
import type { ClaudeUsage, UsageWindow } from "../api/factory";
import { claudeUsageWidget } from "./claude-usage-widget";

/** Sunday 6 December 2026, 14:00 local time. */
const NOW = new Date(2026, 11, 6, 14, 0);
const at = (day: number, hour: number, minute = 0) => new Date(2026, 11, day, hour, minute).toISOString();
const window = (percent: number, resetsAt: string, status: UsageWindow["status"] = "allowed"): UsageWindow => ({ percent, resets_at: resetsAt, status });
const usage = (five: UsageWindow | undefined, week: UsageWindow | undefined): ClaudeUsage => ({ as_of: at(6, 13, 56), five_hour: five, seven_day: week });
const normal = usage(window(26, at(6, 18)), window(45, at(9, 22)));

it("should show a window under 80% as normal", () => {
  const widget = claudeUsageWidget(normal, 0, NOW);

  expect(widget).toEqual({
    asOf: "13:56",
    rows: [
      { label: "5-hour window", percent: "26%", fill: 26, state: "normal", line: "resets 18:00 · in 4 h 0 m" },
      { label: "Weekly", percent: "45%", fill: 45, state: "normal", line: "resets Wed 22:00 · in 3 d 8 h" },
    ],
    paused: undefined,
  });
});

it("should show a window at 80% or more as high", () => {
  const widget = claudeUsageWidget(usage(window(84, at(6, 18)), window(79, at(9, 22))), 0, NOW);

  expect(widget.rows.map((row) => row.state)).toEqual(["high", "normal"]);
});

it("should show a rejected window as limited and say until when agents are paused", () => {
  const widget = claudeUsageWidget(usage(window(100, at(6, 19, 30), "rejected"), window(45, at(9, 22))), 3, NOW);

  expect(widget.rows.map((row) => row.state)).toEqual(["limited", "normal"]);
  expect(widget.paused).toBe("5-hour limit reached. Agents paused until 19:30 · 3 queued tasks wait");
});

it("should name the window that resets later if both are at their limit", () => {
  const widget = claudeUsageWidget(usage(window(100, at(6, 19, 30), "rejected"), window(100, at(9, 22), "rejected")), 1, NOW);

  expect(widget.paused).toBe("Weekly limit reached. Agents paused until Wed 22:00 · 1 queued task waits");
});

it("should show a window past its reset as reset", () => {
  const widget = claudeUsageWidget(usage(window(64, at(6, 13, 0)), window(45, at(9, 22))), 0, NOW);

  expect(widget.rows).toEqual([
    { label: "5-hour window", percent: "—", fill: 0, state: "reset", line: "reset at 13:00 · known after the next agent run" },
    { label: "Weekly", percent: "45%", fill: 45, state: "normal", line: "resets Wed 22:00 · in 3 d 8 h" },
  ]);
});

it("should not say agents are paused once the limit reset", () => {
  const widget = claudeUsageWidget(usage(window(100, at(6, 13, 0), "rejected"), undefined), 2, NOW);

  expect(widget.rows[0]?.state).toBe("reset");
  expect(widget.paused).toBeUndefined();
});

it("should say a missing window is known after the next agent run", () => {
  expect([claudeUsageWidget(undefined, 0, NOW), claudeUsageWidget(usage(undefined, window(45, at(9, 22))), 0, NOW)].map((widget) => widget.rows[0])).toEqual([
    { label: "5-hour window", percent: "—", fill: 0, state: "unknown", line: "known after the next agent run" },
    { label: "5-hour window", percent: "—", fill: 0, state: "unknown", line: "known after the next agent run" },
  ]);
  expect(claudeUsageWidget(undefined, 0, NOW).asOf).toBeUndefined();
});

it("should leave out the queued tasks if none wait", () => {
  const widget = claudeUsageWidget(usage(window(100, at(6, 19, 30), "rejected"), undefined), 0, NOW);

  expect(widget.paused).toBe("5-hour limit reached. Agents paused until 19:30");
});
