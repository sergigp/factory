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

function assistant(...content: unknown[]): string {
  return JSON.stringify({ type: "assistant", message: { role: "assistant", content } });
}
