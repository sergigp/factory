import { expect, it } from "vitest";
import { readTranscript } from "./agent-transcript";

it("should read assistant text and tool calls in order", () => {
  const transcript = readTranscript([
    assistant({ type: "text", text: "Reading the plan." }, { type: "tool_use", id: "t1", name: "Read", input: { file_path: "tasks.md" } }),
    assistant({ type: "text", text: "Now the tests." }),
  ]);

  expect(transcript).toEqual({
    summary: null,
    entries: [
      { kind: "text", text: "Reading the plan." },
      { kind: "tool", id: "t1", name: "Read", summary: "tasks.md", input: { file_path: "tasks.md" }, result: null },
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

  expect(transcript.entries.map((entry) => (entry.kind === "tool" ? entry.result : null))).toEqual([{ text: "exit code 101", error: true }]);
});

function assistant(...content: unknown[]): string {
  return JSON.stringify({ type: "assistant", message: { role: "assistant", content } });
}

function user(...content: unknown[]): string {
  return JSON.stringify({ type: "user", message: { role: "user", content } });
}
