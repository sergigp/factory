import type { Readiness, TaskDetail } from "../api/factory";
import type { Autosave } from "../app/use-autosave";
import type { Need } from "../board/need";
import type { QueueEntry } from "../board/queue-entry";
import { AgentRunningCard } from "./AgentRunningCard";
import { ClosedCard } from "./ClosedCard";
import { NeedsYouCard } from "./NeedsYouCard";
import { NotStartedCard } from "./NotStartedCard";
import { StandingCard } from "./StandingCard";
import type { TaskDocument } from "./task-documents";

/** The one card on top of a task, chosen by what it needs. */
export function StateCard({
  detail,
  readiness,
  queued,
  need,
  request,
  onShowDocument,
  onDone,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued: QueueEntry | undefined;
  need: Need;
  request: Autosave | undefined;
  onShowDocument: (document: TaskDocument) => void;
  onDone: () => void;
}) {
  const standing = <StandingCard task={detail.task} readiness={readiness} queued={queued} need={need} />;
  if (detail.task.phase === "closed" || detail.task.phase === "cancelled") {
    return <ClosedCard detail={detail} source={detail.plan_source} />;
  }
  if (detail.task.archived === true) {
    return standing;
  }
  switch (need) {
    case "questions":
    case "findings":
    case "plan-gap":
    case "blocked":
    case "plan":
    case "approve":
      return <NeedsYouCard detail={detail} need={need} onShowDocument={onShowDocument} onDone={onDone} />;
    case "agent":
      return <AgentRunningCard task={detail.task} findings={detail.findings} />;
    case "start":
      return <NotStartedCard task={detail.task} readiness={readiness} request={request} />;
    case "not-ready":
    case "agent-idle":
    case "review":
    case "merging":
    case "queued":
    case "paused":
    case "limited":
    case "nothing":
      return standing;
    default: {
      const unknown: never = need;
      return unknown;
    }
  }
}
