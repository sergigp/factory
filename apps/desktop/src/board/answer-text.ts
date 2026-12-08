import type { Question } from "../api/factory";

/** The chosen option's text, the answer as written, or undefined while open. */
export function answerText(question: Question): string | undefined {
  if (question.status === "open" || question.answer === undefined) {
    return undefined;
  }
  return question.options.find((option) => option.key === question.answer)?.text ?? question.answer;
}
