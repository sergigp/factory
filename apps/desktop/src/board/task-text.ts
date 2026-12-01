import type { HistoryEntry, Phase, Task } from "../api/factory";

/** What a task is waiting for, which decides what the app offers on it. */
export type Need =
  | "start"
  | "questions"
  | "findings"
  | "blocked"
  | "plan"
  | "agent"
  | "agent-idle"
  | "merge"
  | "nothing";

export type Tone = "human" | "agent" | "neutral";

const PHASE_LABELS: Record<Phase, string> = {
  backlog: "Backlog",
  planning: "Planning",
  "ready-to-build": "Ready to build",
  building: "Building",
  verification: "Verification",
  publishing: "Publishing",
  published: "Published",
  closed: "Closed",
  cancelled: "Cancelled",
};

const AGENT_WORK: Partial<Record<Phase, string>> = {
  planning: "planning",
  building: "building",
  verification: "verifying",
  publishing: "opening the pull request",
};

export function phaseLabel(phase: Phase): string {
  return PHASE_LABELS[phase];
}

export function needOf(task: Task): Need {
  if (task.phase === "closed" || task.phase === "cancelled") {
    return "nothing";
  }
  if (task.blocked !== null) {
    return task.open_questions > 0 ? "questions" : task.findings_awaiting_decision > 0 ? "findings" : "blocked";
  }
  if (task.phase === "backlog") {
    return "start";
  }
  if (task.phase === "ready-to-build") {
    return "plan";
  }
  if (task.phase === "published") {
    return "merge";
  }
  return task.agent_running ? "agent" : "agent-idle";
}

/** Whether the task belongs in "Waiting on you": something stopped and only
 * a human gets it going again. That includes a task that is an agent's to
 * move while no agent runs. The backlog is not there: nothing is stopped. */
export function isWaitingOnYou(task: Task): boolean {
  return ["questions", "findings", "blocked", "plan", "agent-idle"].includes(needOf(task));
}

/** Where the task stands, in one sentence. */
export function statusOf(task: Task): { text: string; tone: Tone } {
  switch (needOf(task)) {
    case "questions":
      return { text: `Waiting on you: ${count(task.open_questions, "question")}`, tone: "human" };
    case "findings":
      return { text: `Waiting on you: ${count(task.findings_awaiting_decision, "finding")} to decide`, tone: "human" };
    case "blocked":
      return { text: `Waiting on you: ${task.blocked}`, tone: "human" };
    case "plan":
      return { text: "Waiting on you: approve the plan", tone: "human" };
    case "agent":
      return { text: `Agent is ${AGENT_WORK[task.phase]}`, tone: "agent" };
    case "agent-idle":
      return { text: "Waiting on you: no agent is running", tone: "human" };
    case "merge":
      return { text: "Pull request is open. Review and merge it on GitHub.", tone: "neutral" };
    case "start":
      return { text: "Not started", tone: "neutral" };
    case "nothing":
      return { text: phaseLabel(task.phase), tone: "neutral" };
  }
}

/** Why the task waits on the human, as a full sentence for the strip. */
export function waitingSentence(task: Task): string {
  switch (needOf(task)) {
    case "questions":
      return `The planner has ${count(task.open_questions, "question")} for you.`;
    case "findings":
      return `Verification found ${count(task.findings_awaiting_decision, "thing")} that ${task.findings_awaiting_decision === 1 ? "needs" : "need"} your decision.`;
    case "plan":
      return "The plan is written and needs your approval before anything is built.";
    case "agent-idle":
      return `It is ready for ${phaseLabel(task.phase).toLowerCase()}, and no agent is running.`;
    default:
      return `Stopped in ${phaseLabel(task.phase)}: ${task.blocked}.`;
  }
}

export function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? "" : "s"}`;
}

/** A history entry as a sentence. */
export function historySentence(entry: HistoryEntry): string {
  const note = entry.note ? `: ${entry.note}` : "";
  switch (entry.event) {
    case "added":
      return "Task added to the backlog.";
    case "plan":
      return "You started planning.";
    case "build":
      return "You approved the plan.";
    case "feedback":
      return `You sent the plan back${note}.`;
    case "answer":
      return `You answered${note}.`;
    case "needs-human":
      return `Stopped for you${note}.`;
    case "gate failed":
      return `Checks failed${note}.`;
    case "close":
      return "You closed the task.";
    case "cancel":
      return "You cancelled the task.";
    case "done":
      return `Moved to ${phaseLabel(entry.to)}${note}.`;
    default:
      return `${entry.event}${note}.`;
  }
}
