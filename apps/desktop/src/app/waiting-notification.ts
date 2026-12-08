import type { Task } from "../api/factory";
import { count } from "../board/count";
import { phaseLabel } from "../board/phase-label";

/** What the factory writes first in `blocked` when a phase used up its
 * rounds, and when the plan has a gap (`Task` in the core). */
const ROUND_CAP = /^round cap reached in [a-z-]+; /;
const PLAN_GAP = /^plan gap(: )?/;

export interface NotificationText {
  title: string;
  body: string;
}

/** What the system notification says when a task starts waiting on the
 * human: the project and the task, then why. `task` is the task as it is
 * after the event; undefined when the app could not read it. */
export function waitingNotification(project: string, slug: string, task: Task | undefined): NotificationText {
  return { title: `${project}: ${slug}`, body: task ? reasonOf(task) : WAITING };
}

const WAITING = "Waiting on you.";

function reasonOf(task: Task): string {
  if (task.blocked !== undefined) {
    return blockedReason(task, task.blocked);
  }
  switch (task.phase) {
    case "ready-to-build":
      return "The plan is ready for you to judge.";
    case "backlog":
      return "Not started: it waits for you to start planning.";
    case "planning":
    case "building":
    case "verification":
    case "publishing":
    case "review":
    case "revise":
    case "merging":
    case "closed":
    case "cancelled":
    case "unknown":
      return WAITING;
    default: {
      const unknown: never = task.phase;
      return unknown;
    }
  }
}

function blockedReason(task: Task, blocked: string): string {
  const phase = phaseLabel(task.phase);
  if (task.open_questions > 0) {
    return `${count(task.open_questions, "question")} for you in ${phase}.`;
  }
  if (task.findings_awaiting_decision > 0) {
    return `${count(task.findings_awaiting_decision, "finding")} to decide in ${phase}.`;
  }
  if (ROUND_CAP.test(blocked)) {
    return `Round cap reached in ${phase}: ${blocked.replace(ROUND_CAP, "")}`;
  }
  if (PLAN_GAP.test(blocked)) {
    const gap = blocked.replace(PLAN_GAP, "");
    return gap === "" ? "The plan has a gap." : `The plan has a gap: ${gap}`;
  }
  return `Stopped in ${phase}: ${blocked}`;
}
