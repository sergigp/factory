import type { Comment } from "../api/factory";
import { commentOutcomeText } from "./comment-text";
import { TextLink } from "../ui/TextLink";

/** The review comments of the task's pull request, oldest first, and what
 * the revise agent did with each; a follow-up opens its backlog task. */
export function CommentsPanel({ comments, onOpenTask }: { comments: readonly Comment[]; onOpenTask: (slug: string) => void }) {
  if (comments.length === 0) {
    return null;
  }
  return (
    <section className="field">
      <h2>Comments on the pull request · {comments.length}</h2>
      <ul className="rows">
        {comments.map((comment) => (
          <li key={comment.id} className="comment">
            <p className="small">
              <span className="strong">{comment.author}</span>
              {comment.bot && (
                <>
                  {" "}
                  <span className="tag">bot</span>
                </>
              )}
              {comment.path !== undefined && <span className="mono muted">{` · ${comment.path}${comment.line === undefined ? "" : `:${comment.line}`}`}</span>}
            </p>
            <p>{comment.body}</p>
            <CommentOutcomeLine comment={comment} onOpenTask={onOpenTask} />
          </li>
        ))}
      </ul>
    </section>
  );
}

function CommentOutcomeLine({ comment, onOpenTask }: { comment: Comment; onOpenTask: (slug: string) => void }) {
  const followUp = comment.outcome?.kind === "follow-up" ? comment.outcome.follow_up : undefined;
  const text = commentOutcomeText(comment.outcome);
  return followUp === undefined ? (
    <p className={`small ${comment.outcome === undefined ? "tone-human" : "muted"}`}>{text}</p>
  ) : (
    <p className="small">
      <TextLink onClick={() => onOpenTask(followUp)}>
        {text}
      </TextLink>
    </p>
  );
}
