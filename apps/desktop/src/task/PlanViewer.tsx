import { useState } from "react";
import type { PlanFile, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor, planFilePath } from "../app/open-outside";
import { messageOf } from "../app/useBoard";
import { PlanMarkdown } from "./PlanMarkdown";

/** The plan as its markdown files, one at a time. */
export function PlanViewer({ task, files }: { task: Task; files: PlanFile[] }) {
  const app = useApp();
  const [selected, setSelected] = useState(files[0]?.path);
  const file = files.find((candidate) => candidate.path === selected) ?? files[0];

  if (!file) {
    return <p className="muted pad">This task has no plan files yet.</p>;
  }
  const folder = task.plan ? `${task.plan}/` : "";

  return (
    <div className="plan">
      <div className="tabs" role="tablist" aria-label="Plan files">
        {files.map((candidate) => (
          <button
            key={candidate.path}
            type="button"
            role="tab"
            aria-selected={candidate.path === file.path}
            className="tab mono"
            onClick={() => setSelected(candidate.path)}
          >
            {candidate.path.replace(folder, "")}
          </button>
        ))}
        <span className="grow" />
        <button
          type="button"
          className="button compact"
          onClick={() => openInEditor(planFilePath(task.worktree, task.plan, file.path)).catch((error) => app.notify(messageOf(error)))}
        >
          Open in VS Code
        </button>
      </div>
      <p className="path mono">{file.path}</p>
      <article className="markdown" role="tabpanel">
        <PlanMarkdown markdown={file.markdown} />
      </article>
    </div>
  );
}
