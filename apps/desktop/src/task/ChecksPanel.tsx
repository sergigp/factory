import { useState } from "react";
import { factory } from "../api/current-factory";
import type { AgentSession, GateCheck, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { messageOf } from "../app/useBoard";
import { phaseLabel, sessionRow } from "../board/task-text";
import { When } from "./When";

type Checks =
  | { status: "not-run" }
  | { status: "running" }
  | { status: "failed"; message: string }
  | { status: "done"; checks: GateCheck[] };

/** Why a task stopped without a question: what failed last, what each
 * agent session ended with, and the checks themselves when asked for.
 * Running them is a full build, so it never happens by itself. */
export function ChecksPanel({ task, sessions }: { task: Task; sessions: AgentSession[] }) {
  const app = useApp();
  const [checks, setChecks] = useState<Checks>({ status: "not-run" });

  const run = () => {
    setChecks({ status: "running" });
    factory
      .gate(app.project, task.slug)
      .then((result) => setChecks({ status: "done", checks: result }))
      .catch((error) => setChecks({ status: "failed", message: messageOf(error) }));
  };

  return (
    <div className="form">
      <div>
        <h1>
          {phaseLabel(task.phase)} stopped: {task.blocked}
        </h1>
        {task.failed_checks && <p className="muted">The last attempt failed: {task.failed_checks}.</p>}
      </div>
      <section className="field">
        <div className="actions center">
          <h2 className="grow">Checks</h2>
          <span className="muted" role="status">
            {checks.status === "running" && "Running the checks in the worktree…"}
            {checks.status === "done" && "Run just now in the worktree"}
          </span>
          <button type="button" className="button compact" disabled={checks.status === "running"} onClick={run}>
            {checks.status === "not-run" ? "Run the checks now" : "Run checks again"}
          </button>
        </div>
        {checks.status === "not-run" && (
          <p className="muted">Runs the build, the tests and the lint in the worktree to show what fails and why. It can take a while.</p>
        )}
        {checks.status === "failed" && <p className="notice danger">{checks.message}</p>}
        {checks.status === "done" && <CheckList checks={checks.checks} />}
      </section>
      <Sessions slug={task.slug} sessions={sessions} running={task.agent_running} />
    </div>
  );
}

/** Each check as Pass or Fail, and the output of the ones that failed. */
export function CheckList({ checks }: { checks: GateCheck[] }) {
  const failed = checks.filter((check) => !check.passed);
  return (
    <>
      <table className="table">
        <tbody>
          {checks.map((check) => (
            <tr key={check.name}>
              <td className={check.passed ? "" : "strong"}>{check.name}</td>
              <td className={check.passed ? "" : "strong tone-danger"}>{check.passed ? "Pass" : "Fail"}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {failed.map((check) => (
        <pre key={check.name} className="output" aria-label={`Output of ${check.name}`}>
          {check.detail}
        </pre>
      ))}
    </>
  );
}

/** Each session, latest first, with what its agent reported; the newest one
 * with no end reads "running" while an agent works on the task. */
export function Sessions({ slug, sessions, running }: { slug: string; sessions: AgentSession[]; running: boolean }) {
  const app = useApp();
  const now = useNow();
  if (sessions.length === 0) {
    return null;
  }
  const newest = sessions[sessions.length - 1];
  return (
    <section className="field">
      <h2>Agent sessions</h2>
      <ul className="rows">
        {[...sessions].reverse().map((session) => {
          const row = sessionRow(session, running, session === newest);
          return (
            <li key={session.log}>
              <When at={session.at} now={now} />
              <span className={row.failed ? "grow tone-danger" : "grow"}>{row.text}</span>
              <button type="button" className="button tiny" onClick={() => app.show({ name: "log", slug, log: session.log })}>
                Open log
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}