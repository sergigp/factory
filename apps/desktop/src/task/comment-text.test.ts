import { expect, it } from "vitest";
import type { CommentOutcome } from "../api/factory";
import { commentOutcomeText } from "./comment-text";

it("should say each comment outcome", () => {
  const outcomes: (CommentOutcome | undefined)[] = [
    undefined,
    { kind: "done", note: "renamed" },
    { kind: "question", note: "which format?", question: "Q3" },
    { kind: "follow-up", note: "split later", follow_up: "export-todos-csv" },
    { kind: "finding", note: "real bug", finding: "F5" },
  ];

  expect(outcomes.map(commentOutcomeText)).toEqual([
    "Waiting for the agent",
    "Done: renamed",
    "Question Q3: which format?",
    "Follow-up export-todos-csv: split later",
    "Finding F5: real bug",
  ]);
});

it("should say a comment outcome the app does not know as unknown, with its note", () => {
  expect(commentOutcomeText({ kind: "unknown", note: "deferred" })).toEqual("Unknown: deferred");
});
