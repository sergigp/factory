import type { ClaudeUsage, UsageWindow } from "../api/factory";
import { clock, untilText, weekdayTime } from "../app/time";

export type UsageRowState = "normal" | "high" | "limited" | "reset" | "unknown";

export interface UsageRow {
  readonly label: "5-hour window" | "Weekly";
  /** "26%", or "—" while unknown or past its reset. */
  readonly percent: string;
  /** How full the bar is, 0 to 100. */
  readonly fill: number;
  readonly state: UsageRowState;
  readonly line: string;
}

export interface UsageWidget {
  /** "as of <time>", the time as the app's clock times say it; undefined when the reading has no time. */
  readonly asOf: string | undefined;
  readonly rows: readonly UsageRow[];
  /** "5-hour limit reached. Agents paused until 19:30 · 3 queued tasks wait"; undefined while no window is at its limit. */
  readonly paused: string | undefined;
}

/** A window from this percent on is "high". */
const HIGH_PERCENT = 80;
const KNOWN_AFTER = "known after the next agent run";

/** What the widget shows of Claude's usage at `now`, with `queued` tasks waiting on an agent. */
export function claudeUsageWidget(usage: ClaudeUsage | undefined, queued: number, now: Date): UsageWidget {
  const windows = [
    { label: "5-hour window" as const, short: "5-hour", window: usage?.five_hour, time: (iso: string) => clock(iso, now) },
    { label: "Weekly" as const, short: "Weekly", window: usage?.seven_day, time: weekdayTime },
  ];
  const rows = windows.map(({ label, window, time }) => row(label, window, time, now));
  const limited = windows
    .flatMap((entry) => (entry.window === undefined ? [] : [{ ...entry, window: entry.window }]))
    .filter(({ window }) => window.status === "rejected" && isLater(window.resets_at, now))
    .sort((a, b) => Date.parse(b.window.resets_at) - Date.parse(a.window.resets_at))[0];
  return {
    asOf: usage?.as_of ? clock(usage.as_of, now) : undefined,
    rows,
    paused: limited === undefined ? undefined : pausedLine(limited.short, limited.time(limited.window.resets_at), queued),
  };
}

function row(label: UsageRow["label"], window: UsageWindow | undefined, time: (iso: string) => string, now: Date): UsageRow {
  if (window === undefined) {
    return { label, percent: "—", fill: 0, state: "unknown", line: KNOWN_AFTER };
  }
  if (!isLater(window.resets_at, now)) {
    return { label, percent: "—", fill: 0, state: "reset", line: `reset at ${time(window.resets_at)} · ${KNOWN_AFTER}` };
  }
  const state: UsageRowState = window.status === "rejected" ? "limited" : window.percent >= HIGH_PERCENT ? "high" : "normal";
  return {
    label,
    percent: `${window.percent}%`,
    fill: Math.min(100, Math.max(0, window.percent)),
    state,
    line: `resets ${time(window.resets_at)} · in ${untilText(window.resets_at, now)}`,
  };
}

function isLater(iso: string, now: Date): boolean {
  return Date.parse(iso) > now.getTime();
}

function pausedLine(window: string, until: string, queued: number): string {
  const waiting = queued === 0 ? "" : ` · ${queued} queued ${queued === 1 ? "task waits" : "tasks wait"}`;
  return `${window} limit reached. Agents paused until ${until}${waiting}`;
}
