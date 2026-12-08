import { expect, it } from "vitest";
import { readMore, readTranscript, summaryLine } from "./agent-transcript";

it("should read assistant text and tool calls in order", () => {
  const transcript = readTranscript([
    assistant({ type: "text", text: "Reading the plan." }, { type: "tool_use", id: "t1", name: "Read", input: { file_path: "tasks.md" } }),
    assistant({ type: "text", text: "Now the tests." }),
  ]);

  expect(transcript).toEqual({
    summary: undefined,
    entries: [
      { kind: "text", text: "Reading the plan." },
      { kind: "tool", id: "t1", name: "Read", summary: "tasks.md", input: { file_path: "tasks.md" }, result: undefined },
      { kind: "text", text: "Now the tests." },
    ],
  });
});

it("should attach a tool result to its call", () => {
  const transcript = readTranscript([
    assistant({ type: "tool_use", id: "t1", name: "Read", input: { file_path: "tasks.md" } }, { type: "tool_use", id: "t2", name: "Read", input: { file_path: "design.md" } }),
    user({ type: "tool_result", tool_use_id: "t2", content: [{ type: "text", text: "# Design" }] }),
    user({ type: "tool_result", tool_use_id: "t1", content: "# Tasks" }),
  ]);

  expect(transcript.entries).toEqual([
    { kind: "tool", id: "t1", name: "Read", summary: "tasks.md", input: { file_path: "tasks.md" }, result: { text: "# Tasks", error: false } },
    { kind: "tool", id: "t2", name: "Read", summary: "design.md", input: { file_path: "design.md" }, result: { text: "# Design", error: false } },
  ]);
});

it("should mark a failed tool result", () => {
  const transcript = readTranscript([
    assistant({ type: "tool_use", id: "t1", name: "Bash", input: { command: "cargo test" } }),
    user({ type: "tool_result", tool_use_id: "t1", content: "exit code 101", is_error: true }),
  ]);

  expect(transcript.entries.map((entry) => (entry.kind === "tool" ? entry.result : undefined))).toEqual([{ text: "exit code 101", error: true }]);
});

it("should leave out system messages and unknown blocks", () => {
  const transcript = readTranscript([
    JSON.stringify({ type: "system", subtype: "init", session_id: "s1" }),
    assistant({ type: "thinking", thinking: "Hmm." }, { type: "text", text: "Done." }),
    user({ type: "text", text: "a reminder" }),
    JSON.stringify({ type: "rate_limit_event" }),
  ]);

  expect(transcript).toEqual({ summary: undefined, entries: [{ kind: "text", text: "Done." }] });
});

it("should keep a line that is not JSON as raw", () => {
  const transcript = readTranscript([assistant({ type: "text", text: "Starting." }), "claude: command not found", "42", ""]);

  expect(transcript.entries).toEqual([
    { kind: "text", text: "Starting." },
    { kind: "raw", text: "claude: command not found" },
    { kind: "raw", text: "42" },
  ]);
});

it("should summarise a tool call by what it works on", () => {
  const long = "x".repeat(130);
  const transcript = readTranscript([
    assistant(
      call("Bash", { command: "cargo test -p factory-core\ncargo clippy", description: "Run the tests" }),
      call("Read", { file_path: "/repo/tasks.md" }),
      call("Grep", { pattern: "fn main", path: "src" }),
      call("WebFetch", { url: "https://example.com", prompt: "Read it" }),
      call("Task", { description: "Review the change", prompt: "…" }),
      call("mcp__x__y", { a: 1 }),
      call("Bash", { command: long }),
    ),
  ]);

  expect(transcript.entries.map((entry) => (entry.kind === "tool" ? entry.summary : undefined))).toEqual([
    "cargo test -p factory-core",
    "/repo/tasks.md",
    "fn main",
    "https://example.com",
    "Review the change",
    '{"a":1}',
    `${"x".repeat(119)}…`,
  ]);
});

it("should read the session summary from the result", () => {
  const transcript = readTranscript([
    assistant({ type: "text", text: "Done." }),
    JSON.stringify({ type: "result", subtype: "success", duration_ms: 75000, num_turns: 52, total_cost_usd: 1.8437, is_error: false }),
  ]);
  const failed = readTranscript([JSON.stringify({ type: "result", is_error: true })]);

  expect(transcript).toEqual({ summary: { seconds: 75, turns: 52, cost: 1.8437, error: false }, entries: [{ kind: "text", text: "Done." }] });
  expect(summaryLine(transcript.summary!)).toEqual("1m 15s · 52 turns · $1.84");
  expect(summaryLine(failed.summary!)).toEqual("ended in an error");
});

it("should read more lines into a transcript as if read at once", () => {
  const first = [assistant({ type: "text", text: "Building." }, call("Bash", { command: "cargo test" }))];
  const more = [
    user({ type: "tool_result", tool_use_id: "Bash", content: "exit code 101", is_error: true }),
    "",
    "claude: lost the connection",
    JSON.stringify({ type: "result", duration_ms: 75000, num_turns: 2, total_cost_usd: 0.5, is_error: true }),
  ];

  expect(readMore(readTranscript(first), more)).toEqual(readTranscript([...first, ...more]));
});

function call(name: string, input: unknown) {
  return { type: "tool_use", id: name, name, input };
}

function assistant(...content: unknown[]): string {
  return JSON.stringify({ type: "assistant", message: { role: "assistant", content } });
}

function user(...content: unknown[]): string {
  return JSON.stringify({ type: "user", message: { role: "user", content } });
}
