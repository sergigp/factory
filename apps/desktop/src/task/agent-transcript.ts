/** An agent session's log read as a transcript: what the agent said, the
 * tools it called with what they answered, and how the session ended. */

/** A tool the agent called, with what it answered once it did. */
export interface ToolCall {
  kind: "tool";
  id: string;
  name: string;
  /** What the call works on, in one line. */
  summary: string;
  input: unknown;
  result: { text: string; error: boolean } | null;
}

/** One thing of the transcript: the agent's text, a tool call, or a line
 * that could not be read, as it is. */
export type TranscriptEntry = { kind: "text"; text: string } | ToolCall | { kind: "raw"; text: string };

/** How the session ended, as its last line says. */
export interface SessionSummary {
  seconds: number | null;
  turns: number | null;
  cost: number | null;
  error: boolean;
}

export interface Transcript {
  /** Null while the session has not ended. */
  summary: SessionSummary | null;
  entries: TranscriptEntry[];
}

/** The transcript of a session's log, line by line. */
export function readTranscript(lines: string[]): Transcript {
  void lines;
  return { summary: null, entries: [] };
}

/** "1m 15s · 52 turns · $1.84". */
export function summaryLine(summary: SessionSummary): string {
  void summary;
  return "";
}
