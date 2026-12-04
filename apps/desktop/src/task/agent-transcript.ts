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
  return { summary: null, entries: lines.filter((line) => line.trim() !== "").flatMap((line) => entriesOf(JSON.parse(line) as Message)) };
}

/** "1m 15s · 52 turns · $1.84". */
export function summaryLine(summary: SessionSummary): string {
  void summary;
  return "";
}

/** The part of a stream-json message the transcript reads. */
interface Message {
  type?: unknown;
  message?: { content?: unknown };
}

interface Block {
  type?: unknown;
  text?: unknown;
  id?: unknown;
  name?: unknown;
  input?: unknown;
}

function entriesOf(message: Message): TranscriptEntry[] {
  if (message.type !== "assistant") {
    return [];
  }
  return blocksOf(message).flatMap(assistantEntry);
}

function blocksOf(message: Message): Block[] {
  const content = message.message?.content;
  return Array.isArray(content) ? (content as Block[]) : [];
}

function assistantEntry(block: Block): TranscriptEntry[] {
  if (block.type === "text" && typeof block.text === "string") {
    return [{ kind: "text", text: block.text }];
  }
  if (block.type === "tool_use") {
    const name = String(block.name);
    return [{ kind: "tool", id: String(block.id), name, summary: toolSummary(name, block.input), input: block.input, result: null }];
  }
  return [];
}

/** What a tool call works on, in one line. */
function toolSummary(name: string, input: unknown): string {
  void name;
  const fields = (input ?? {}) as Record<string, unknown>;
  return String(fields.file_path);
}
