import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor } from "../app/open-outside";
import { messageOf } from "../shared/error-message";

/** "Open worktree in VS Code"; nothing for a task without a worktree. */
export function OpenWorktree({ task }: { task: Task }) {
  const app = useApp();
  const { worktree } = task;
  if (!worktree) {
    return null;
  }
  return (
    <div className="actions">
      <button type="button" className="button compact" onClick={() => void openInEditor(worktree).catch((error) => app.notify(messageOf(error)))}>
        Open worktree in VS Code
      </button>
    </div>
  );
}
