import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { knownOr } from "./known-or";

const CommentOutcome = z.object({
  kind: knownOr(["done", "question", "follow-up", "finding"], "unknown"),
  note: z.string(),
  finding: absentWhenNull(z.string()),
  question: absentWhenNull(z.string()),
  follow_up: absentWhenNull(z.string()),
});

/** The server's JSON for a review comment, read as a `Comment`. */
export const WireComment = z.object({
  id: z.string(),
  kind: knownOr(["inline", "conversation", "review"], "unknown"),
  author: z.string(),
  bot: z.boolean(),
  path: absentWhenNull(z.string()),
  line: absentWhenNull(z.number()),
  body: z.string(),
  created_at: z.string(),
  outcome: absentWhenNull(CommentOutcome),
});
export type WireComment = z.output<typeof WireComment>;

/** `GET …/comments`. */
export const WireCommentList = z.object({ comments: z.array(WireComment) });
