import type { CommentOutcome } from "../api/factory";

/** What the revise agent did with a review comment, in words; empty while it did nothing. */
export function commentOutcomeText(outcome: CommentOutcome | undefined): string {
  void outcome;
  return "";
}
