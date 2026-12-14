import { useState } from "react";
import type { Decision, Finding, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { sendAnswer } from "../app/moves";
import { count } from "../board/count";
import { InlineCode } from "../ui/InlineCode";

const DECISIONS: { value: Decision; label: string }[] = [
  { value: "fix", label: "Fix it" },
  { value: "leave", label: "Leave it" },
  { value: "amend", label: "Amend plan" },
  { value: "plan", label: "The scope must change, plan again" },
];

const STATUS_LABELS: Record<Finding["status"], string> = {
  unknown: "Unknown",
  fixed: "Fixed",
  "needs-decision": "Needs your decision",
  "to-fix": "To fix",
  "to-amend": "Plan to amend",
  "plan-gap": "Plan must change",
  left: "Left",
};

/** The findings of verification that wait for a decision. */
export function FindingsPanel({ task, findings, onDone }: { task: Task; findings: Finding[]; onDone: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const waiting = findings.filter((finding) => finding.status === "needs-decision");
  const [decisions, setDecisions] = useState<Record<string, Decision>>(() =>
    Object.fromEntries(waiting.map((finding) => [finding.id, finding.recommendation ?? "fix"])),
  );
  const [comment, setComment] = useState("");
  const [sending, setSending] = useState(false);
  const backToPlanning = Object.values(decisions).includes("plan");

  const send = async () => {
    setSending(true);
    const sent = await app.act(() => sendAnswer(factory, app.project, task.slug, { questions: {}, findings: decisions, comment }));
    setSending(false);
    if (sent) {
      app.notify(backToPlanning ? "Decisions sent. The task is back in Planning." : "Decisions sent. An agent resumed verification.");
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
      <div>
        <h1>
          {count(waiting.length, "finding")} {waiting.length === 1 ? "needs" : "need"} your decision
        </h1>
        <p className="muted">Verification fixed what it could on its own. Its recommendation is selected.</p>
      </div>
      {waiting.map((finding) => (
        <fieldset key={finding.id} className="question">
          <legend>
            <span className="muted">{finding.id}</span> · <InlineCode text={finding.summary} />
          </legend>
          <p className="meta">
            <span className={`badge severity-${finding.severity}`}>{capital(finding.severity)}</span>
            <span className="muted">{capital(finding.category)}</span>
          </p>
          {finding.location !== "" && <code className="code-line">{finding.location}</code>}
          {finding.risk && (
            <p>
              <span className="strong">At stake:</span> {finding.risk}
            </p>
          )}
          <div className="actions">
            {DECISIONS.map((decision) => (
              <label key={decision.value} className={`choice${decisions[finding.id] === decision.value ? " chosen" : ""}`}>
                <input
                  type="radio"
                  name={finding.id}
                  checked={decisions[finding.id] === decision.value}
                  onChange={() => setDecisions({ ...decisions, [finding.id]: decision.value })}
                />
                <span>
                  <span className="strong">{decision.label}</span>
                  {decision.value === finding.recommendation && <span className="muted"> · recommended</span>}
                </span>
              </label>
            ))}
          </div>
        </fieldset>
      ))}
      <div className="field divided">
        <label htmlFor="findings-comment" className="strong">
          Anything else for the agent? (optional)
        </label>
        <textarea id="findings-comment" className="input" rows={2} value={comment} onChange={(event) => setComment(event.target.value)} />
      </div>
      <div className="actions center">
        <button type="submit" className="button primary large" disabled={sending}>
          {sending ? "Sending…" : backToPlanning ? "Send decisions, plan again" : "Send decisions, resume verification"}
        </button>
        <span className="muted">
          {backToPlanning ? "A plan change sends the task back to Planning." : "A fresh agent applies your decisions."}
        </span>
      </div>
      <FindingsList findings={findings.filter((finding) => finding.status !== "needs-decision")} title="Already settled" />
    </form>
  );
}

/** Findings as a list: each with its severity and status as chips, what it found, and where as code. */
export function FindingsList({ findings, title }: { findings: Finding[]; title: string }) {
  if (findings.length === 0) {
    return null;
  }
  return (
    <section className="field divided">
      <h2>
        {title} · {findings.length}
      </h2>
      <ul className="finding-list" aria-label={title}>
        {findings.map((finding) => (
          <li key={finding.id} className="finding">
            <p className="meta">
              <span className="muted">{finding.id}</span>
              <span className={`badge severity-${finding.severity}`}>{capital(finding.severity)}</span>
              <span className={`chip status-${finding.status}`}>{STATUS_LABELS[finding.status]}</span>
              <span className="muted">{capital(finding.category)}</span>
            </p>
            <p className="finding-summary">
              <InlineCode text={finding.summary} />
            </p>
            {finding.location !== "" && <code className="code-line">{finding.location}</code>}
          </li>
        ))}
      </ul>
    </section>
  );
}

function capital(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}
