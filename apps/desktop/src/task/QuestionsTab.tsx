import type { Question } from "../api/factory";

export function QuestionsTab({ questions }: { questions: readonly Question[] }) {
  return (
    <ul className="rows">
      {questions.map((question) => (
        <li key={question.id}>{question.question}</li>
      ))}
    </ul>
  );
}
