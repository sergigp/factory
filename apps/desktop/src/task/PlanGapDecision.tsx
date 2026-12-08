import { useState } from "react";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { sendAnswer } from "../app/moves";

/** The required decision for the planner, sent as the answer's comment. */
export function PlanGapDecision({ slug, onDone }: { slug: string; onDone: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const [decision, setDecision] = useState("");
  const [busy, setBusy] = useState(false);

  const send = async () => {
    setBusy(true);
    const went = await app.act(() => sendAnswer(factory, app.project, slug, { questions: {}, findings: {}, comment: decision }));
    setBusy(false);
    if (went) {
      app.notify("Decision sent. An agent resumed planning.");
      onDone();
    }
  };

  return (
    <>
      <p>Say how the plan changes. The planner revises it from your decision.</p>
      <label htmlFor="plan-gap-decision" className="strong">
        Your decision for the planner
      </label>
      <textarea id="plan-gap-decision" className="input" rows={4} value={decision} onChange={(event) => setDecision(event.target.value)} />
      <button type="button" className="button primary" disabled={busy || decision.trim() === ""} onClick={() => void send()}>
        {busy ? "Sending…" : "Send decision, plan again"}
      </button>
    </>
  );
}
