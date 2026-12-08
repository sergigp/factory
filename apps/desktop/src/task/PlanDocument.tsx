import type { PlanFile, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor, planFilePath } from "../app/open-outside";
import { messageOf } from "../shared/error-message";
import { PlanMarkdown } from "./PlanMarkdown";
import { planFileName } from "../api/plan-files";

/** One plan file rendered, headed by its name; with several, a button to choose each. */
export function PlanDocument({ task, files, chosen, onChoose }: { task: Task; files: readonly PlanFile[]; chosen?: string; onChoose?: (path: string) => void }) {
  const app = useApp();
  const file = files.find((candidate) => candidate.path === chosen) ?? files[0];
  if (!file) {
    return null;
  }
  return (
    <>
      <div className="document-head">
        <h2 className="mono">{planFileName(file.path, task.plan)}</h2>
        <span className="grow" />
        <button
          type="button"
          className="button compact"
          onClick={() => void openInEditor(planFilePath(task.worktree, task.plan, file.path)).catch((error) => app.notify(messageOf(error)))}
        >
          Open in VS Code
        </button>
      </div>
      {files.length > 1 && (
        <div className="filters" role="group" aria-label="Plan files">
          {files.map((candidate) => (
            <button key={candidate.path} type="button" className="filter mono" aria-pressed={candidate.path === file.path} onClick={() => onChoose?.(candidate.path)}>
              {planFileName(candidate.path, task.plan)}
            </button>
          ))}
        </div>
      )}
      <div className="markdown">
        {file.path.endsWith(".md") ? (
          <PlanMarkdown markdown={file.markdown} />
        ) : (
          <pre>
            <code>{file.markdown}</code>
          </pre>
        )}
      </div>
    </>
  );
}
