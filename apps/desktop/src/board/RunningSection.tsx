import type { CSSProperties, MouseEvent } from "react";
import type { SchedulerStatus, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { elapsed, useNow } from "../app/time";
import { LogBox } from "../ui/LogBox";
import { PhaseBadge } from "../ui/PhaseBadge";
import { ProgressBar } from "../ui/ProgressBar";
import { SectionHeader } from "../ui/SectionHeader";
import { spentText } from "./cost-text";
import { LiveTail } from "./LiveTail";
import { buildProgress, buildProgressText, runningProgress } from "./running-progress";
import { taskHeading } from "./task-heading";
import { TaskTitle } from "./TaskTitle";
import { TextLink } from "../ui/TextLink";

/** A card per task with an agent running, two to a row, each with the live tail of its log. */
export function RunningSection({ tasks, scheduler }: { tasks: readonly Task[]; scheduler: SchedulerStatus | undefined }) {
  if (tasks.length === 0) {
    return null;
  }
  const hint = scheduler === undefined ? "agent slots busy" : `${scheduler.running.length} of ${scheduler.max_agents} agent slots busy`;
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
  const spent = spentText(running, task.cost_usd);
  const progress = buildProgress(task);
  return (
    <article
      className="card running-card"
      style={{ "--phase-edge": `var(--phase-${task.phase}-text)` } as CSSProperties}
      onClick={(event) => opensTask(event) && app.go({ name: "task", slug: task.slug })}
    >
      <div className="running-head">
        <PhaseBadge phase={task.phase} />
        {progress ? (
          <>
            <ProgressBar value={progress.done} max={progress.total} label="Plan progress" />
            <span>{buildProgressText(progress)}</span>
          </>
        ) : (
          <span>{runningProgress(task)}</span>
        )}
        <span className="agent-state">agent running</span>
        {spent && <span className="running-spent">{spent}</span>}
      </div>
      <TaskTitle task={task} />
      <LogBox label={`Log of ${taskHeading(task)}`}>{log && <LiveTail key={log} project={app.project} slug={task.slug} log={log} />}</LogBox>
      <div className="card-links">
        {log && (
          <TextLink onClick={() => app.show({ name: "log", slug: task.slug, log })}>
            Full log
          </TextLink>
        )}
      </div>
    </article>
  );
}

/** Whether a click on the card opens the task: not from inside a button, link, field or dialog, and not ending a text selection. */
function opensTask(event: MouseEvent<HTMLElement>): boolean {
  const control = (event.target as Element).closest("button, a, input, textarea, select, dialog");
  return !control && (window.getSelection()?.isCollapsed ?? true);
}
