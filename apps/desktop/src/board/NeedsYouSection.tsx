import type { Factory, Readiness, Task } from "../api/factory";
import { useApp, type AppActions } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { approvePlan, sendAnswer } from "../app/moves";
import { useNow } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { TextLink } from "../ui/TextLink";
import { needsYouCard, type NeedsYouAction, type NeedsYouMove } from "./needs-you";
import { PullRequestButton } from "./PullRequestButton";
import { TaskTitle } from "./TaskTitle";
import { ApproveButton } from "../task/PullRequestActions";

interface Props {
  tasks: readonly Task[];
  readiness: Readiness;
  elsewhere: readonly { name: string; waiting: number }[];
  onProject: (name: string) => void;
}

/** Every task that waits on the human, one amber card each with its move; other projects' waiting tasks are announced. */
export function NeedsYouSection({ tasks, readiness, elsewhere, onProject }: Props) {
  const now = useNow();
  if (tasks.length === 0 && elsewhere.length === 0) {
    return null;
  }
  return (
    <section className="section-needs-you" aria-label="Needs you">
      {tasks.length > 0 && (
        <SectionHeader title="Needs you" hint="nothing moves until you act">
          {elsewhere.map((project) => (
            <ElsewherePill key={project.name} project={project} onProject={onProject} />
          ))}
        </SectionHeader>
      )}
      {tasks.length === 0 && (
        <div className="section-header">
          {elsewhere.map((project) => (
            <ElsewherePill key={project.name} project={project} onProject={onProject} />
          ))}
        </div>
      )}
      <div className="needs-cards">
        {tasks.map((task) => (
          <NeedsYouCardView key={task.slug} task={task} readiness={readiness} now={now} />
        ))}
      </div>
    </section>
  );
}

function ElsewherePill({ project, onProject }: { project: { name: string; waiting: number }; onProject: (name: string) => void }) {
  return (
    <button type="button" className="pill" onClick={() => onProject(project.name)}>
      {project.waiting} waiting in {project.name}
    </button>
  );
}

function NeedsYouCardView({ task, readiness, now }: { task: Task; readiness: Readiness; now: Date }) {
  const card = needsYouCard(task, readiness, now);
  return (
    <article className={`card needs${card.failure ? " failure" : ""}${card.longWait ? " long-wait" : ""}`}>
      <span className="phase-column">
        <PhaseBadge phase={task.phase} />
      </span>
      <div className="card-main">
        <TaskTitle task={task} />
        <p className="needs-line">{card.line}</p>
        {card.longWait && <p className="long-wait-warning">Waiting longer than usual</p>}
      </div>
      <div className="actions">
        {card.primary && <PrimaryMove task={task} action={card.primary} />}
        {card.secondary && <SecondaryMove task={task} action={card.secondary} />}
      </div>
    </article>
  );
}

function PrimaryMove({ task, action }: { task: Task; action: NeedsYouAction }) {
  const app = useApp();
  const factory = useFactory();
  if (action.move === "approve") {
    return <ApproveButton task={task} label={action.label} primary />;
  }
  return (
    <button type="button" className="button primary" onClick={() => makeMove(app, factory, task, action.move)}>
      {action.label}
    </button>
  );
}

function SecondaryMove({ task, action }: { task: Task; action: NeedsYouAction }) {
  const app = useApp();
  const factory = useFactory();
  if (action.move === "open-pull-request") {
    return <PullRequestButton url={task.pull_request_url} size="card" />;
  }
  return <TextLink onClick={() => makeMove(app, factory, task, action.move)}>{action.label}</TextLink>;
}

function makeMove(app: AppActions, factory: Factory, task: Task, move: NeedsYouMove): void {
  const open = () => app.go({ name: "task", slug: task.slug });
  switch (move) {
    case "answer":
    case "decide-findings":
    case "decide-plan-gap":
    case "review-plan":
    case "see-what-failed":
      return open();
    case "build":
      void app.act(() => approvePlan(factory, app.project, task.slug));
      return;
    case "approve":
    case "open-pull-request":
      return;
    case "retry":
      void app.act(() => sendAnswer(factory, app.project, task.slug, { questions: {}, findings: {}, comment: "" }));
      return;
    case "start-agent":
      void app.act(() => factory.run(app.project, task.slug));
      return;
  }
}
