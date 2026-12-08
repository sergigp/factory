import type { Phase, Readiness, Task } from "../api/factory";
import { ago, elapsed } from "../app/time";
import { count } from "./count";
import { needOf } from "./need";
import { phaseLabel } from "./phase-label";

export type NeedsYouMove =
  | "answer"
  | "decide-findings"
  | "decide-plan-gap"
  | "build"
  | "review-plan"
  | "approve"
  | "open-pull-request"
  | "see-what-failed"
  | "retry"
  | "start-agent";

export interface NeedsYouAction {
  readonly move: NeedsYouMove;
  readonly label: string;
}

export interface NeedsYouCard {
  /** "<why> · waiting <t>" or "Agent stuck: <why>[ (<checks>)] · gave up <ago>". */
  readonly line: string;
  readonly failure: boolean;
  readonly longWait: boolean;
  /** The card's one primary button. */
  readonly primary: NeedsYouAction | undefined;
  /** A text link, or the pull request button. */
  readonly secondary: NeedsYouAction | undefined;
}

/** How long a task usually waits on a person in a phase, in hours; a longer wait is a warning. */
export const USUAL_WAIT_HOURS: Partial<Record<Phase, number>> = { planning: 4, "ready-to-build": 24, review: 24 };
const OTHER_USUAL_WAIT_HOURS = 8;
/** What the factory writes first in `blocked` when a phase used up its rounds. */
const ROUND_CAP_REACHED = "round cap reached";

export function needsYouCard(task: Task, readiness: Readiness, now: Date): NeedsYouCard {
  const waiting = `waiting ${elapsed(task.updated_at, now)}`;
  const longWait = isLongWait(task, now);
  const card = (line: string, [primary, secondary]: readonly NeedsYouAction[], failure = false): NeedsYouCard => ({ line, failure, longWait, primary, secondary });
  const number = pullRequestNumber(task.pull_request_url);

  const need = needOf(task, readiness, undefined);
  switch (need) {
    case "questions": {
      const who = task.phase === "planning" ? "the planner" : "the agent";
      return card(`${count(task.open_questions, "question")} from ${who} · ${waiting}`, [
        { move: "answer", label: `Answer ${count(task.open_questions, "question")}` },
      ]);
    }
    case "findings":
      return card(`${count(task.findings_awaiting_decision, "finding")} to decide · ${waiting}`, [
        { move: "decide-findings", label: `Decide ${count(task.findings_awaiting_decision, "finding")}` },
      ]);
    case "plan-gap":
      return card(`Sent back from ${phaseLabel(task.plan_gap?.from ?? task.phase)}: the plan must change · ${waiting}`, [
        { move: "decide-plan-gap", label: "Decide" },
      ]);
    case "blocked": {
      return card(
        `Agent stuck: ${stuckWhy(task)} · gave up ${ago(task.updated_at, now)}`,
        [
          { move: "retry", label: "Retry" },
          { move: "see-what-failed", label: "See what failed" },
        ],
        true,
      );
    }
    case "plan":
      return card(`The plan waits for your approval · ${waiting}`, [
        { move: "build", label: "Build" },
        { move: "review-plan", label: "Review plan" },
      ]);
    case "approve":
      return card(`Pull request${number ? ` #${number}` : ""} waits for your approval · ${waiting}`, [
        { move: "approve", label: "Approve and merge" },
        ...(task.pull_request_url ? [{ move: "open-pull-request" as const, label: "Open PR ↗" }] : []),
      ]);
    case "not-ready":
      return card(`No agent starts until the project is ready · ${waiting}`, []);
    case "agent-idle":
      return card(
        `No agent is running${task.problem === undefined ? "" : `: ${task.problem}`} · ${waiting}`,
        readiness.ready ? [{ move: "start-agent", label: "Start agent" }] : [],
      );
    case "start":
    case "agent":
    case "review":
    case "merging":
    case "queued":
    case "paused":
    case "limited":
    case "nothing":
      return card(`Waiting for you · ${waiting}`, []);
    default: {
      const unknown: never = need;
      return unknown;
    }
  }
}

/** Whether the task has waited longer than is usual in its phase. */
export function isLongWait(task: Task, now: Date): boolean {
  const hours = USUAL_WAIT_HOURS[task.phase] ?? OTHER_USUAL_WAIT_HOURS;
  return now.getTime() - new Date(task.updated_at).getTime() > hours * 3_600_000;
}

/** "42" from ".../pull/42"; undefined otherwise. */
export function pullRequestNumber(url: string | undefined): string | undefined {
  return url === undefined ? undefined : /\/pull\/(\d+)(?:[/?#]|$)/.exec(url)?.[1];
}

/** "<1 m", "5 m", "1 h", "2 d": how long since `iso`, in its largest unit. */
export function waited(iso: string, now: Date): string {
  const minutes = Math.max(0, Math.floor((now.getTime() - new Date(iso).getTime()) / 60_000));
  if (minutes < 1) {
    return "<1 m";
  }
  if (minutes < 60) {
    return `${minutes} m`;
  }
  return minutes < 24 * 60 ? `${Math.floor(minutes / 60)} h` : `${Math.floor(minutes / (24 * 60))} d`;
}

/** "3 failed builds (lint)" or "2 failed rounds" by phase when the round cap
 * blocked the task; otherwise the blocked reason, so another block after a
 * failed gate is not read as a failed build. */
function stuckWhy(task: Task): string {
  if (task.failed_gates === 0 || !task.blocked?.startsWith(ROUND_CAP_REACHED)) {
    return `${task.blocked}`;
  }
  const rounds = count(task.failed_gates, task.phase === "building" ? "failed build" : "failed round");
  return task.failed_checks ? `${rounds} (${task.failed_checks})` : rounds;
}
