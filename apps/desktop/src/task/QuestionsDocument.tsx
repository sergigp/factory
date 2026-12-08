import type { Question } from "../api/factory";
import { answerText } from "../board/answer-text";

/** Every question the task asked, in the order asked, with its answer or "Not answered yet". */
export function QuestionsDocument({ questions }: { questions: readonly Question[] }) {
  return (
    <>
      <h2>Questions</h2>
      <ul className="rows" aria-label="Questions">
        {questions.map((question) => {
          const answer = answerText(question);
          return (
            <li key={question.id}>
              <span className="when muted">{question.id}</span>
              <span className="grow">
                {question.question}
                <br />
                <span className={answer === undefined ? "muted" : "strong"}>{answer ?? "Not answered yet"}</span>
              </span>
            </li>
          );
        })}
      </ul>
    </>
  );
}
