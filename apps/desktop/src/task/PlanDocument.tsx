import type { PlanFile, PlanSource, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor, planFilePath } from "../app/open-outside";
import { openingOutside } from "../board/opening-outside";
import { messageOf } from "../shared/error-message";
import { PlanMarkdown } from "./PlanMarkdown";
import { planFileUrl, planSourceLine } from "./plan-source";
import { planFileName } from "../api/plan-files";

/** One plan file rendered, headed by its name; with several, a button to choose each. */
export function PlanDocument({
  task,
  files,
  source,
  chosen,
  onChoose,
}: {
  task: Task;
  files: readonly PlanFile[];
  source?: PlanSource;
  chosen?: string;
  onChoose?: (path: string) => void;
}) {
  const file = files.find((candidate) => candidate.path === chosen) ?? files[0];
  if (!file) {
    return null;
  }
  return (
    <>
      <div className="document-head">
        <h2 className="mono">{planFileName(file.path, task.plan)}</h2>
        <span className="grow" />
        <PlanFileOpener task={task} source={source} path={file.path} />
      </div>
      {source && <p className="small muted">{planSourceLine(source)}</p>}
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

/** "Open in VS Code" on a plan file of a task with a worktree, else "Open on GitHub" when it was read from a branch of one with a pull request. */
export function PlanFileOpener({ task, source, path }: { task: Task; source: PlanSource | undefined; path: string }) {
  const app = useApp();
  if (task.worktree) {
    return (
      <button
        type="button"
        className="button compact"
        onClick={() => void openInEditor(planFilePath(task.worktree, source?.folder ?? task.plan, path)).catch((error) => app.notify(messageOf(error)))}
      >
        Open in VS Code
      </button>
    );
  }
  const url = planFileUrl(task, source, planFileName(path, task.plan));
  if (url === undefined) {
    return null;
  }
  return (
    <a className="button compact" href={url} onClick={openingOutside(app, url)}>
      Open on GitHub
    </a>
  );
}
