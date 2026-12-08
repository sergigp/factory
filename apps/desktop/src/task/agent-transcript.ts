/** An agent session's log read as a transcript: what the agent said, the
 * tools it called with what they answered, and how the session ended. */

/** The longest a tool call's line gets. */
const SUMMARY_LENGTH = 120;

/** The input field that says what each known tool works on. */
const SUMMARY_FIELDS: Record<string, string> = {
  Bash: "command",
  Read: "file_path",
  Write: "file_path",
  Edit: "file_path",
  MultiEdit: "file_path",
  Grep: "pattern",
  Glob: "pattern",
  WebFetch: "url",
  Task: "description",
  Agent: "description",
};

/** The part of a stream-json message the transcript reads. */
interface Message {
  type?: unknown;
  duration_ms?: unknown;
  num_turns?: unknown;
  total_cost_usd?: unknown;
  is_error?: unknown;
  message?: { content?: unknown };
}

interface Block {
  type?: unknown;
  text?: unknown;
  id?: unknown;
  name?: unknown;
  input?: unknown;
  tool_use_id?: unknown;
  is_error?: unknown;
  content?: unknown;
}

/** A line of the log: a stream-json message, or the line as it is when it
 * is not a JSON object. */
type Line = { message: Message } | { raw: string };

/** A tool the agent called, with what it answered once it did. */
export interface ToolCall {
  kind: "tool";
  id: string;
  name: string;
  /** What the call works on, in one line. */
  summary: string;
  input: unknown;
  result: { text: string; error: boolean } | undefined;
}

/** One thing of the transcript: the agent's text, a tool call, or a line
 * that could not be read, as it is. */
export type TranscriptEntry = { kind: "text"; text: string } | ToolCall | { kind: "raw"; text: string };

/** How the session ended, as its last line says. */
export interface SessionSummary {
  seconds: number | undefined;
  turns: number | undefined;
  cost: number | undefined;
  error: boolean;
}

export interface Transcript {
  /** Null while the session has not ended. */
  summary: SessionSummary | undefined;
  entries: TranscriptEntry[];
}

/** The transcript of a session's log, line by line. */
export function readTranscript(lines: string[]): Transcript {
  return readMore({ summary: undefined, entries: [] }, lines);
}

/** `transcript` with `lines` that came after it read into it: only these
 * lines are read. */
export function readMore(transcript: Transcript, lines: string[]): Transcript {
  const parsed = lines.filter((line) => line.trim() !== "").map(parse);
  return { summary: summaryOf(parsed) ?? transcript.summary, entries: parsed.reduce(readLine, transcript.entries) };
}

/** "1m 15s · 52 turns · $1.84". */
export function summaryLine(summary: SessionSummary): string {
  const parts = [
    summary.seconds === undefined ? undefined : `${Math.floor(summary.seconds / 60)}m ${summary.seconds % 60}s`,
    summary.turns === undefined ? undefined : `${summary.turns} turns`,
    summary.cost === undefined ? undefined : `$${summary.cost.toFixed(2)}`,
    summary.error ? "ended in an error" : undefined,
  ];
  return parts.filter((part) => part !== undefined).join(" · ");
}

function parse(line: string): Line {
  try {
    const value: unknown = JSON.parse(line);
    // A line that says `null` is JSON, but no message.
    // eslint-disable-next-line no-restricted-syntax
    return typeof value === "object" && value !== null && !Array.isArray(value) ? { message: value } : { raw: line };
  } catch {
    return { raw: line };
  }
}

/** How the session ended, from its last `result` message. */
function summaryOf(lines: Line[]): SessionSummary | undefined {
  const result = lines.flatMap((line) => ("message" in line && line.message.type === "result" ? [line.message] : [])).pop();
  if (result === undefined) {
    return undefined;
  }
  return {
    seconds: typeof result.duration_ms === "number" ? Math.round(result.duration_ms / 1000) : undefined,
    turns: numberOr(result.num_turns),
    cost: numberOr(result.total_cost_usd),
    error: result.is_error === true,
  };
}

function numberOr(value: unknown): number | undefined {
  return typeof value === "number" ? value : undefined;
}

/** The entries so far, with what one more line adds to them. */
function readLine(entries: TranscriptEntry[], line: Line): TranscriptEntry[] {
  if ("raw" in line) {
    return [...entries, { kind: "raw", text: line.raw }];
  }
  const { message } = line;
  if (message.type === "assistant") {
    return [...entries, ...blocksOf(message).flatMap(assistantEntry)];
  }
  if (message.type === "user") {
    return blocksOf(message).reduce(withResult, entries);
  }
  return entries;
}

/** The entries with a `tool_result` block given to the call it answers. */
function withResult(entries: TranscriptEntry[], block: Block): TranscriptEntry[] {
  if (block.type !== "tool_result") {
    return entries;
  }
  const result = { text: resultText(block.content), error: block.is_error === true };
  return entries.map((entry) => (entry.kind === "tool" && entry.id === block.tool_use_id ? { ...entry, result } : entry));
}

/** A result's content: a string, or text blocks. */
function resultText(content: unknown): string {
  if (typeof content === "string") {
    return content;
  }
  return Array.isArray(content)
    ? (content as Block[]).flatMap((part) => (typeof part.text === "string" ? [part.text] : [])).join("\n")
    : "";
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
    return [{ kind: "tool", id: String(block.id), name, summary: toolSummary(name, block.input), input: block.input, result: undefined }];
  }
  return [];
}

/** What a tool call works on, in one line. */
function toolSummary(name: string, input: unknown): string {
  const field = SUMMARY_FIELDS[name];
  const value = field === undefined ? undefined : ((input ?? {}) as Record<string, unknown>)[field];
  const text = typeof value === "string" ? value : (JSON.stringify(input) ?? "");
  return cut(text.split("\n")[0] ?? "");
}

function cut(line: string): string {
  return line.length > SUMMARY_LENGTH ? `${line.slice(0, SUMMARY_LENGTH - 1)}…` : line;
}
