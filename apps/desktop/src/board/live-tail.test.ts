import { expect, it } from "vitest";
import { readTranscript } from "../task/agent-transcript";
import { liveTailLines } from "./live-tail";

const say = (text: string) => JSON.stringify({ type: "assistant", message: { content: [{ type: "text", text }] } });
const call = (id: string, name: string, input: unknown) =>
  JSON.stringify({ type: "assistant", message: { content: [{ type: "tool_use", id, name, input }] } });

it("should give the last five entries one line each", () => {
  const transcript = readTranscript(["one", "two", "three", "four", "five", "six", "seven"].map(say));

  expect(liveTailLines(transcript)).toEqual(["three", "four", "five", "six", "seven"]);
});

it("should give a message's first line only", () => {
  const transcript = readTranscript([say("Planning the work.\nFirst the tests,\nthen the code."), "not json"]);

  expect(liveTailLines(transcript)).toEqual(["Planning the work.", "not json"]);
});

it("should give a tool call as its name and what it works on", () => {
  const transcript = readTranscript([
    call("t1", "Read", { file_path: "src/todo.rs" }),
    call("t2", "Bash", { command: "cargo test\ncargo clippy" }),
    call("t3", "Mystery", { a: 1 }),
  ]);

  expect(liveTailLines(transcript)).toEqual(["Read src/todo.rs", "Bash cargo test", 'Mystery {"a":1}']);
});
