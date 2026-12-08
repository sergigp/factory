import type { Task } from "../api/factory";
import { count } from "../board/count";
import { OpenWorktree } from "./OpenWorktree";

/** What the task's branch changes against its base, as counts. */
export function ChangesDocument({ task }: { task: Task }) {
  if (!task.changes) {
    return null;
  }
  const { files, insertions, deletions } = task.changes;
  return (
    <>
      <h2>Changes</h2>
      <p>
        {count(files, "file")} changed, +{insertions} −{deletions}
      </p>
      <div className="actions">
        <OpenWorktree task={task} />
      </div>
    </>
  );
}
