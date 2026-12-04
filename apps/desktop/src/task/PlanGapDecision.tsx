import { useApp } from "../app/app-context";
import { sendAnswer } from "../app/moves";

/** The required decision for the planner, sent as the answer's comment. */
export function PlanGapDecision({ slug, onDone }: { slug: string; onDone(): void }) {
  const app = useApp();

  const send = async () => {
    if (await app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment: "" }))) {
      onDone();
    }
  };

  return (
    <section className="move">
      <h2>Your decision</h2>
      <button type="button" className="button primary" onClick={send}>
        Send decision, plan again
      </button>
    </section>
  );
}
