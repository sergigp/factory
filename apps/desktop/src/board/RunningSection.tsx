import type { CSSProperties } from "react";
import type { SchedulerStatus, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { elapsed, useNow } from "../app/time";
import { LogBox } from "../ui/LogBox";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { costText } from "./cost-text";
import { LiveTail } from "./LiveTail";
import { runningProgress } from "./running-progress";
import { taskHeading } from "./task-text";
import { TaskTitle } from "./TaskTitle";
import { TextLink } from "../ui/TextLink";

/** A card per task with an agent running, two to a row, each with the live tail of its log. */
export function RunningSection({ tasks, scheduler }: { tasks: readonly Task[]; scheduler: SchedulerStatus | null }) {
  if (tasks.length === 0) {
    return null;
  }
  const hint = scheduler === null ? "agent slots busy" : `${scheduler.running.length} of ${scheduler.max_agents} agent slots busy`;
  return (
    <section aria-label="Running">
      <SectionHeader title="Running" hint={hint} />
      <div className="running-cards">
        {tasks.map((task) => (
          <RunningCard key={task.slug} task={task} />
        ))}
      </div>
    </section>
  );
}

function RunningCard({ task }: { task: Task }) {
  const app = useApp();
  const now = useNow();
  const started = task.agent_started_at;
  const running = started && !Number.isNaN(new Date(started).getTime()) ? elapsed(started, now) : undefined;
  const log = task.current_log;
  const spent = [running, costText(task.cost_usd)].filter((part) => part !== undefined).join(" · ");
  return (
    <article className="card running-card" style={{ "--phase-edge": `var(--phase-${task.phase}-text)` } as CSSProperties}>
      <div className="running-head">
        <PhaseBadge phase={task.phase} />
        <span>{runningProgress(task)}</span>
        <span className="agent-state">agent running</span>
        {spent !== "" && <span className="running-spent">{spent}</span>}
      </div>
      <TaskTitle task={task} />
      <LogBox label={`Log of ${taskHeading(task)}`}>{log && <LiveTail key={log} project={app.project} slug={task.slug} log={log} />}</LogBox>
      <div className="card-links">
        <TextLink onClick={() => app.go({ name: "task", slug: task.slug })}>
          Open task
        </TextLink>
        {log && (
          <TextLink onClick={() => app.show({ name: "log", slug: task.slug, log })}>
            Full log
          </TextLink>
        )}
      </div>
    </article>
  );
}
