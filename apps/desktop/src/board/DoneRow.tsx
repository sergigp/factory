import type { ReactNode } from "react";
import type { ArchivedTask, Phase } from "../api/factory";
import { tookText } from "../archive/archive-text";
import { PhaseBadge } from "../ui/PhaseBadge";
import { costText } from "./cost-text";
import { endedText } from "./ended-text";
import { PullRequestButton } from "./PullRequestButton";

export interface DoneRowProps {
  readonly phase: Phase;
  readonly title: ReactNode;
  readonly agentSeconds: number | undefined;
  readonly costUsd: number | undefined;
  /** Undefined, or unknown, says "Closed". */
  readonly outcome: ArchivedTask["outcome"] | undefined;
  readonly endedAt: string;
  readonly pullRequestUrl: string | undefined;
  readonly now: Date;
}

/** An ended task, as the board's Done recently and the Archive list it: phase, title, agent time, cost,
 * how and when it ended, and its pull request. Lives in a `.done-rows` grid, so the columns line up. */
export function DoneRow({ phase, title, agentSeconds, costUsd, outcome, endedAt, pullRequestUrl, now }: DoneRowProps) {
  return (
    <li className="row">
      <span className="phase-column">
        <PhaseBadge phase={phase} />
      </span>
      <div className="row-main">{title}</div>
      <span className="row-took" title="Agent time">
        {agentSeconds ? tookText(agentSeconds) : undefined}
      </span>
      <span className="row-cost" title="Cost">
        {costText(costUsd)}
      </span>
      <span className={`row-outcome outcome${outcome === undefined ? "" : ` outcome-${outcome}`}`}>{endedText(outcome, endedAt, now)}</span>
      <span className="row-pr">
        <PullRequestButton url={pullRequestUrl} size="row" />
      </span>
    </li>
  );
}
