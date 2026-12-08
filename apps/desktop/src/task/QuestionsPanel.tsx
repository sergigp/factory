import { useState } from "react";
import type { Question, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { ImageDrop } from "../app/ImageDrop";
import { sendAnswer } from "../app/moves";
import { count } from "../board/count";
import { phaseLabel } from "../board/phase-label";
import { TextLink } from "../ui/TextLink";

const OWN = "__own__";

/** The questions a task stopped on. The agent's recommendation is filled
 * in, so sending as it is accepts all of them. */
export function QuestionsPanel({ task, questions, onShowAnswers, onDone }: { task: Task; questions: Question[]; onShowAnswers: () => void; onDone: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const open = questions.filter((question) => question.status === "open");
  const earlier = questions.filter((question) => question.status === "answered");
  const [choices, setChoices] = useState<Record<string, string>>(() =>
    Object.fromEntries(open.map((question) => [question.id, question.options.length > 0 ? question.recommendation : OWN])),
  );
  const [words, setWords] = useState<Record<string, string>>(() =>
    Object.fromEntries(open.map((question) => [question.id, question.options.length > 0 ? "" : question.recommendation])),
  );
  const [comment, setComment] = useState("");
  const [images, setImages] = useState<File[]>([]);
  const [sending, setSending] = useState(false);
  const [noting, setNoting] = useState(false);

  const missing = open.filter((question) => choices[question.id] === OWN && (words[question.id] ?? "").trim() === "");

  const send = async () => {
    setSending(true);
    const answers = Object.fromEntries(
      open.map((question) => [question.id, choices[question.id] === OWN ? (words[question.id] ?? "") : (choices[question.id] ?? "")]),
    );
    const sent = await app.act(() => sendAnswer(factory, app.project, task.slug, { questions: answers, findings: {}, comment }, images));
    setSending(false);
    if (sent) {
      app.notify(`Answers sent. An agent resumed ${phaseLabel(task.phase).toLowerCase()}.`);
      onDone();
    }
  };

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        void send();
      }}
    >
      {open.map((question) => (
        <fieldset key={question.id} className="question">
          <legend>
            {open.length > 1 && <span className="muted">{question.id} · </span>}
            {question.question}
          </legend>
          {question.context && (
            <details>
              <summary>Agent's full context</summary>
              <p className="muted">{question.context}</p>
            </details>
          )}
          {question.options.map((option) => (
            <label key={option.key} className={`choice${choices[question.id] === option.key ? " chosen" : ""}`}>
              <input
                type="radio"
                name={question.id}
                checked={choices[question.id] === option.key}
                onChange={() => setChoices({ ...choices, [question.id]: option.key })}
              />
              <span>
                {option.text}
                {option.key === question.recommendation && <span className="muted"> · recommended</span>}
              </span>
            </label>
          ))}
          {question.options.length > 0 ? (
            <label className={`choice${choices[question.id] === OWN ? " chosen" : ""}`}>
              <input
                type="radio"
                name={question.id}
                checked={choices[question.id] === OWN}
                onChange={() => setChoices({ ...choices, [question.id]: OWN })}
              />
              <span className="nowrap">Own answer</span>
              <input
                type="text"
                className="input grow"
                aria-label={`${question.id}, own answer`}
                value={words[question.id] ?? ""}
                onFocus={() => setChoices({ ...choices, [question.id]: OWN })}
                onChange={(event) => setWords({ ...words, [question.id]: event.target.value })}
              />
            </label>
          ) : (
            <>
              <textarea
                className="input"
                rows={2}
                aria-label={`${question.id}, your answer`}
                value={words[question.id] ?? ""}
                onChange={(event) => setWords({ ...words, [question.id]: event.target.value })}
              />
              <p className="small muted">Filled in with the agent's recommendation. Edit it to answer differently.</p>
            </>
          )}
        </fieldset>
      ))}
      {noting && (
        <div className="field">
          <label htmlFor="answer-comment" className="strong">
            Anything else for the agent? (optional)
          </label>
          <ImageDrop images={images} onAdd={(added) => setImages([...images, ...added])} onRemove={(removed) => setImages(images.filter((image) => image !== removed))} disabled={sending}>
            <textarea id="answer-comment" className="input" rows={2} value={comment} onChange={(event) => setComment(event.target.value)} />
          </ImageDrop>
        </div>
      )}
      <div className="actions center">
        <button type="submit" className="button primary large" disabled={sending || missing.length > 0}>
          {sending ? "Sending…" : `Send ${open.length === 1 ? "answer" : "answers"}, resume ${phaseLabel(task.phase).toLowerCase()}`}
        </button>
        {!noting && (
          <button type="button" className="button" onClick={() => setNoting(true)}>
            Add a note or image
          </button>
        )}
        {missing.length > 0 && <span className="muted">Write your own answer for {missing.map((question) => question.id).join(", ")}, or pick an option.</span>}
        <span className="grow" />
        {earlier.length > 0 && <TextLink onClick={onShowAnswers}>{count(earlier.length, "earlier answer")}</TextLink>}
      </div>
    </form>
  );
}
