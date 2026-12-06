import type { Phase, Readiness, Task } from "../api/factory";
import { ago } from "../app/time";
import { count, needOf, phaseLabel } from "./task-text";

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

export interface NeedsYouCard {
  /** "<why> · waiting <t>" or, for a failure, "<reason>[ (failed check: C)] · gave up <ago>". */
  readonly line: string;
  readonly failure: boolean;
  readonly longWait: boolean;
  /** The main move first, then at most one secondary, each with its button's label. */
  readonly moves: readonly { readonly move: NeedsYouMove; readonly label: string }[];
}

/** How long a task usually waits on a person in a phase, in hours; a longer wait is a warning. */
export const USUAL_WAIT_HOURS: Partial<Record<Phase, number>> = { planning: 4, "ready-to-build": 24, review: 24 };
const OTHER_USUAL_WAIT_HOURS = 8;

export function needsYouCard(task: Task, readiness: Readiness, now: Date): NeedsYouCard {
  const waiting = `waiting ${waited(task.updated_at, now)}`;
  const longWait = isLongWait(task, now);
  const card = (line: string, moves: NeedsYouCard["moves"], failure = false): NeedsYouCard => ({ line, failure, longWait, moves });
  const number = pullRequestNumber(task.pull_request_url);

  switch (needOf(task, readiness, null)) {
    case "questions": {
      const who = task.phase === "planning" ? "the planner" : "the agent";
      return card(`${count(task.open_questions, "question")} from ${who} · ${waiting}`, [
        { move: "answer", label: `Answer ${count(task.open_questions, "question")}` },
      ]);
    }
    case "findings":
      return card(`${count(task.findings_awaiting_decision, "finding")} from verification · ${waiting}`, [
        { move: "decide-findings", label: `Decide ${count(task.findings_awaiting_decision, "finding")}` },
      ]);
    case "plan-gap":
      return card(`Plan gap${task.plan_gap?.reason ? `: ${task.plan_gap.reason}` : ` from ${phaseLabel(task.plan_gap?.from ?? task.phase)}`} · ${waiting}`, [
        { move: "decide-plan-gap", label: "Decide the plan gap" },
      ]);
    case "blocked": {
      const check = task.failed_checks ? ` (failed check: ${task.failed_checks})` : "";
      return card(
        `${task.blocked}${check} · gave up ${ago(task.updated_at, now)}`,
        [
          { move: "see-what-failed", label: "See what failed" },
          { move: "retry", label: "Retry" },
        ],
        true,
      );
    }
    case "plan":
      return card(`The plan is written and needs your approval · ${waiting}`, [
        { move: "build", label: "Build" },
        { move: "review-plan", label: "Review plan" },
      ]);
    case "approve":
      return card(`Pull request${number ? ` #${number}` : ""} waits for your approval · ${waiting}`, [
        { move: "approve", label: "Approve and merge" },
        ...(task.pull_request_url ? [{ move: "open-pull-request" as const, label: `Open PR${number ? ` #${number}` : ""} ↗` }] : []),
      ]);
    case "not-ready":
      return card(`Ready for ${phaseLabel(task.phase).toLowerCase()}, but the project is not ready · ${waiting}`, []);
    case "agent-idle":
      return card(
        `Ready for ${phaseLabel(task.phase).toLowerCase()}, no agent is running${task.problem === null ? "" : `: ${task.problem}`} · ${waiting}`,
        readiness.ready ? [{ move: "start-agent", label: "Start agent" }] : [],
        task.problem !== null,
      );
    default:
      return card(`Waiting for you · ${waiting}`, []);
  }
}

/** Whether the task has waited longer than is usual in its phase. */
export function isLongWait(task: Task, now: Date): boolean {
  const hours = USUAL_WAIT_HOURS[task.phase] ?? OTHER_USUAL_WAIT_HOURS;
  return now.getTime() - new Date(task.updated_at).getTime() > hours * 3_600_000;
}

/** "42" from ".../pull/42"; undefined otherwise. */
export function pullRequestNumber(url: string | null): string | undefined {
  return url === null ? undefined : /\/pull\/(\d+)(?:[/?#]|$)/.exec(url)?.[1];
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
