import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openOutside } from "../app/open-outside";
import { messageOf } from "../shared/error-message";
import { TextLink } from "../ui/TextLink";
import { pullRequestFacts } from "./pull-request-facts";

/** The facts of the task's pull request; nothing without one. */
export function PullRequestCard({ task }: { task: Task }) {
  const app = useApp();
  const facts = pullRequestFacts(task);
  if (!facts) {
    return null;
  }
  const title = facts.number === undefined ? "Pull request" : `Pull request ${facts.number}`;
  return (
    <section className="card pull-request-card" aria-label={title}>
      <div className="state-head">
        <h2>{title}</h2>
        {facts.state && <span className="tag">{facts.state}</span>}
      </div>
      {facts.checks.length > 0 && (
        <ul className="small" aria-label="CI checks">
          {facts.checks.map((check) => (
            <li key={check} className={check.startsWith("✕") ? "tone-danger" : undefined}>
              {check}
            </li>
          ))}
        </ul>
      )}
      {facts.review && <p className="small">{facts.review}</p>}
      {facts.branch && <p className="small muted">{facts.branch}</p>}
      <TextLink onClick={() => void openOutside(task.pull_request_url ?? "").catch((error) => app.notify(messageOf(error)))}>Open on GitHub ↗</TextLink>
    </section>
  );
}
