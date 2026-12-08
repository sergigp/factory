import type { CommentOutcome } from "../api/factory";

/** What the revise agent did with a review comment, in words: "Waiting for
 * the agent" while it did nothing, else "Done", "Question <id>",
 * "Follow-up <slug>" or "Finding <id>" with the outcome's note. */
export function commentOutcomeText(outcome: CommentOutcome | undefined): string {
  return outcome === undefined ? "Waiting for the agent" : `${outcomeName(outcome)}: ${outcome.note}`;
}

function outcomeName(outcome: CommentOutcome): string {
  switch (outcome.kind) {
    case "done":
      return "Done";
    case "question":
      return `Question ${outcome.question ?? ""}`.trimEnd();
    case "follow-up":
      return `Follow-up ${outcome.follow_up ?? ""}`.trimEnd();
    case "finding":
      return `Finding ${outcome.finding ?? ""}`.trimEnd();
    case "unknown":
      return "Unknown";
  }
}
