import type { Comment } from "../api/factory";

/** The review comments of the task's pull request, and what the revise agent did with each. */
export function CommentsPanel(props: { comments: readonly Comment[]; onOpenTask: (slug: string) => void }) {
  void props;
  return <></>;
}
