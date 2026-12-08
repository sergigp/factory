import type { GateCheck, HistoryDetails, Outcome, Phase, SessionUsage } from "../factory";

/** The server's JSON for an entry of a task's history. */
export interface WireHistoryEntry {
  at: string;
  event: string;
  from: Phase;
  to: Phase;
  note: string | null;
}

/** The server's JSON for an entry of a task's timeline. */
export type WireTimelineEntry =
  | { kind: "history"; at: string; phase: Phase; event: string; from: Phase; to: Phase; note: string | null; details?: HistoryDetails | null }
  | { kind: "session"; at: string; phase: Phase; log: string; ended: string | null; seconds: number | null; outcome: Outcome | null; usage: SessionUsage | null }
  | { kind: "gate"; at: string; phase: Phase; passed: boolean; checks: GateCheck[] }
  | { kind: "run-failed"; at: string; phase: Phase; message: string };

/** The server's JSON for an entry of a project's activity. */
export interface WireActivityEntry {
  task: string;
  number: number | null;
  title: string | null;
  entry: WireTimelineEntry;
}
