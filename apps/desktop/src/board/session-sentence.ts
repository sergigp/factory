import { duration, elapsed } from "../app/time";
import type { AgentSession, Outcome } from "../api/factory";
import { phaseLabel } from "./phase-label";

/** A session as "<Phase> agent: <how it ended>, <duration>, <reported
 * outcome>". One with no end recorded is at work when `running`, and
 * otherwise was cut short, as by a server that stopped. */
export function sessionSentence(
  session: AgentSession,
  running: boolean,
  now: Date,
): string {
  const agent = `${phaseLabel(session.phase)} agent`;
  if (session.ended === undefined && running) {
    return `${agent}: running for ${elapsed(session.at, now)}`;
  }
  const parts = [
    session.ended ?? "no end recorded",
    duration(session.seconds),
    outcomeWords(session.outcome),
  ];
  return `${agent}: ${parts.filter((part) => part !== undefined).join(", ")}`;
}

/** What an agent reported, in words. */
export function outcomeWords(outcome: Outcome | undefined): string {
  switch (outcome) {
    case "done":
      return "reported done";
    case "plan-gap":
      return "reported a gap in the plan";
    case "needs-human":
      return "stopped for you";
    case "unknown":
      return "reported an outcome the app does not know";
    case undefined:
      return "reported nothing";
  }
}
