import type { Question } from "../api/factory";
import { answerText } from "../board/answer-text";
import { InlineCode } from "../ui/InlineCode";

/** Every question the task asked, in the order asked, with its answer or "Not answered yet". */
export function QuestionsDocument({ questions }: { questions: readonly Question[] }) {
  return (
    <>
      <h2>Questions</h2>
      <ol className="question-list" aria-label="Questions">
        {questions.map((question) => {
          const answer = answerText(question);
          return (
            <li key={question.id}>
              <p className="question-text">
                <span className="chip">{question.id}</span>
                <span>
                  <InlineCode text={question.question} />
                </span>
              </p>
              <p className={answer === undefined ? "question-answer muted" : "question-answer"}>
                <span className="label">Answer</span>
                <span>{answer === undefined ? "Not answered yet" : <InlineCode text={answer} />}</span>
              </p>
            </li>
          );
        })}
      </ol>
    </>
  );
}
