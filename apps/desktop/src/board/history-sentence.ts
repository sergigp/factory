import type { HistoryEntry } from "../api/factory";
import { phaseLabel } from "./phase-label";

/** A history entry as a sentence. The events are the ones the factory
 * records (`Task` in the core); one this does not know is shown as it is. */
export function historySentence(entry: HistoryEntry): string {
  const note = entry.note ? `: ${entry.note}` : "";
  switch (entry.event) {
    case "created":
      return "Task added to the backlog.";
    case "edited":
      return "You edited the description.";
    case "started":
      return "You started planning.";
    case "approved":
      return `You approved the plan${note}.`;
    case "auto build":
      return `The plan went to building without approval (auto build)${note}.`;
    case "feedback":
      return `You sent the plan back${note}.`;
    case "answered":
      return `You answered${note}.`;
    case "decided":
      return `You decided${note}.`;
    case "agent started":
      return `An agent started ${phaseLabel(entry.to).toLowerCase()}.`;
    case "agent stalled":
      return `The agent ended with nothing to act on${note}.`;
    case "reported done":
      return `The agent said it is done${note}.`;
    case "reported plan-gap":
      return `The agent found a gap in the plan${note}.`;
    case "needs-human":
      return `Stopped for you${note}.`;
    case "gate failed":
      return `Checks failed${note}.`;
    case "done":
      return `Moved to ${phaseLabel(entry.to)}${note}.`;
    case "plan-gap":
      return `Back to ${phaseLabel(entry.to)} for a gap in the plan${note}.`;
    case "closed":
      return "You closed the task.";
    case "cancelled":
      return "You cancelled the task.";
    case "revise":
      return `Sent to revise${note}.`;
    case "rebased":
      return `The factory rebased the branch${note}.`;
    case "round cap reached":
      return `Too many revise rounds: stopped for you${note}.`;
    case "route auto":
      return `Route: merges alone${note}.`;
    case "route human":
      return `Route: needs a person${note}.`;
    case "ready to merge":
      return `Ready to merge${note}.`;
    case "merge postponed":
      return `Merge put off${note}.`;
    case "merge failed":
      return `The merge failed${note}.`;
    case "merged":
      return `Merged${note}.`;
    case "merged outside":
      return "Merged outside the factory.";
    case "pull request closed":
      return "The pull request was closed.";
    default:
      return commentSentence(entry.event, note) ?? `${entry.event}${note}.`;
  }
}

/** "Comment <id>: <outcome><note>." for a `comment <id> <outcome>` event; undefined for any other. */
function commentSentence(event: string, note: string): string | undefined {
  const comment = /^comment (\S+) (\S+)$/.exec(event) ?? undefined;
  return comment === undefined ? undefined : `Comment ${comment[1]}: ${comment[2]}${note}.`;
}
