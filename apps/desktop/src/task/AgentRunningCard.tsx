import type { CSSProperties } from "react";
import type { Finding, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { LiveTail } from "../board/LiveTail";
import { taskHeading } from "../board/task-heading";
import { LogBox } from "../ui/LogBox";
import { TextLink } from "../ui/TextLink";
import { askedWhen, runningLine } from "./state-card-text";

/** The card of a task an agent is working on: what it does, the tail of its log, and when you will be asked. */
export function AgentRunningCard({ task, findings }: { task: Task; findings: readonly Finding[] }) {
  const app = useApp();
  const now = useNow();
  const log = task.current_log;
  return (
    <section className="card state-card running-state" aria-label="Agent running" style={{ "--phase-edge": `var(--phase-${task.phase}-text)` } as CSSProperties}>
      <div className="state-head">
        <span className="strong live-state">{runningLine(task, now)}</span>
        {log && <TextLink onClick={() => app.show({ name: "log", slug: task.slug, log })}>Full log</TextLink>}
      </div>
      <LogBox label={`Log of ${taskHeading(task)}`}>{log && <LiveTail key={log} project={app.project} slug={task.slug} log={log} />}</LogBox>
      <p className="small muted">{askedWhen(task, findings)}</p>
    </section>
  );
}
