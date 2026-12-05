import { useState } from "react";
import type { PlanFile, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor, planFilePath } from "../app/open-outside";
import { messageOf } from "../app/useBoard";
import { PlanMarkdown } from "./PlanMarkdown";
import { planFileLabel, planFilesInOrder } from "./plan-files";

/** The plan as its files, listed beside the one shown. The file chosen is the
 * caller's when it passes `chosen` and `onChoose`; otherwise the viewer's own. */
export function PlanViewer({ task, files, chosen, onChoose }: { task: Task; files: PlanFile[]; chosen?: string; onChoose?(path: string): void }) {
  const app = useApp();
  const ordered = planFilesInOrder(files, task.plan);
  const [own, setOwn] = useState(ordered[0]?.path);
  const selected = onChoose ? chosen : own;
  const setSelected = onChoose ?? setOwn;
  const file = ordered.find((candidate) => candidate.path === selected) ?? ordered[0];

  if (!file) {
    return <p className="muted pad">This task has no plan files yet.</p>;
  }

  return (
    <div className="plan">
      <div className="plan-files" role="tablist" aria-label="Plan files" aria-orientation="vertical">
        {ordered.map((candidate) => (
          <button
            key={candidate.path}
            type="button"
            role="tab"
            aria-selected={candidate.path === file.path}
            className="plan-file mono"
            title={candidate.path}
            onClick={() => setSelected(candidate.path)}
          >
            {planFileLabel(candidate, task.plan)}
          </button>
        ))}
      </div>
      <div className="plan-content">
        <div className="path">
          <span className="mono">{file.path}</span>
          <span className="grow" />
          <button
            type="button"
            className="button compact"
            onClick={() => openInEditor(planFilePath(task.worktree, task.plan, file.path)).catch((error) => app.notify(messageOf(error)))}
          >
            Open in VS Code
          </button>
        </div>
        <article className="markdown" role="tabpanel">
          {file.path.endsWith(".md") ? (
            <PlanMarkdown markdown={file.markdown} />
          ) : (
            <pre>
              <code>{file.markdown}</code>
            </pre>
          )}
        </article>
      </div>
    </div>
  );
}
