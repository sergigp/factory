import { expect, it } from "vitest";
import type { Question } from "../api/factory";
import { answerText } from "./answer-text";

it("should say the answer of a question as its option's text or as written", () => {
  const options = [
    { key: "a", text: "In a table of their own" },
    { key: "b", text: "On the task row" },
  ];

  expect([
    answerText(question({ options, answer: "b" })),
    answerText(question({ options, answer: "Somewhere else" })),
    answerText(question({ options: [], answer: "In ~/.config/todo/" })),
  ]).toEqual(["On the task row", "Somewhere else", "In ~/.config/todo/"]);
});

it("should say no answer while a question is open or has none", () => {
  expect([
    answerText(question({ status: "open", answer: undefined })),
    answerText(question({ status: "open", answer: "a" })),
    answerText(question({ answer: undefined })),
  ]).toEqual([undefined, undefined, undefined]);
});

function question(overrides: Partial<Question>): Question {
  return {
    id: "Q1",
    phase: "planning",
    question: "Where should due dates be stored?",
    context: undefined,
    options: [{ key: "a", text: "In a table of their own" }],
    recommendation: "a",
    status: "answered",
    answer: "a",
    ...overrides,
  };
}
