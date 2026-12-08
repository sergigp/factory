import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";

/** "‹ Board / #31" (or "‹ Archive / #31"), the back link going there. */
export function TaskBreadcrumb({ task, from }: { task: Task; from?: "archive" }) {
  const app = useApp();
  return (
    <nav className="breadcrumb" aria-label="Breadcrumb">
      <button type="button" className="breadcrumb-back" onClick={() => app.go({ name: from ?? "board" })}>
        {from === "archive" ? "‹ Archive" : "‹ Board"}
      </button>
      {task.number !== undefined && (
        <>
          <span className="breadcrumb-divider" aria-hidden="true">
            /
          </span>
          <span className="strong">#{task.number}</span>
        </>
      )}
    </nav>
  );
}
