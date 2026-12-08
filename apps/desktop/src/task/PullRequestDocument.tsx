import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useComments } from "../app/use-comments";
import { CommentsPanel } from "./CommentsPanel";
import { PullRequestCard } from "./PullRequestCard";

/** The pull request's facts, then its review comments once read. */
export function PullRequestDocument({ task }: { task: Task }) {
  const app = useApp();
  const comments = useComments(app.project, task.slug);
  return (
    <>
      <PullRequestCard task={task} />
      {comments.status === "failed" && <p className="notice danger">{comments.message}</p>}
      {comments.status === "loaded" && <CommentsPanel comments={comments.value} onOpenTask={(slug) => app.go({ name: "task", slug })} />}
    </>
  );
}
