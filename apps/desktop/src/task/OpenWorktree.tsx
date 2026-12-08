import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor } from "../app/open-outside";
import { messageOf } from "../shared/error-message";

/** The button that opens the worktree in VS Code; nothing for a task without one. */
export function OpenWorktree({ task, label = "Open worktree in VS Code", className = "button compact" }: { task: Task; label?: string; className?: string }) {
  const app = useApp();
  const { worktree } = task;
  if (!worktree) {
    return null;
  }
  return (
    <button type="button" className={className} onClick={() => void openInEditor(worktree).catch((error) => app.notify(messageOf(error)))}>
      {label}
    </button>
  );
}
