import { useState } from "react";
import { Refusal, type Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { openInEditor } from "../app/open-outside";
import { messageOf } from "../shared/error-message";
import { phaseLabel } from "../board/phase-label";
import { taskHeading } from "../board/task-heading";
import { Dialog } from "./Dialog";
import { TextLink } from "../ui/TextLink";

/** Cancels a task, stopping the agent at work on it first. If the factory refuses to protect uncommitted work, it
 * says so here and asks before discarding it. */
export function CancelDialog({ task, onClose }: { task: Task; onClose: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const [workAtRisk, setWorkAtRisk] = useState(false);
  const [discard, setDiscard] = useState(false);
  const [busy, setBusy] = useState(false);

  const cancel = async () => {
    setBusy(true);
    try {
      await factory.cancel(app.project, task.slug, discard);
      onClose();
      app.go({ name: "board" });
      app.notify(task.branch ? `Cancelled. The branch ${task.branch} is kept.` : "Cancelled.");
    } catch (error) {
      if (error instanceof Refusal && error.code === "work-would-be-lost") {
        setWorkAtRisk(true);
      } else {
        onClose();
        await app.act(() => {
          throw error;
        });
      }
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      title="Cancel this task?"
      subtitle={`${taskHeading(task)} · in ${phaseLabel(task.phase)}`}
      onClose={onClose}
      footer={
        <>
          {task.worktree && (
            <button
              type="button"
              className="button"
              onClick={() => void openInEditor(task.worktree ?? "").catch((error) => app.notify(messageOf(error)))}
            >
              Open worktree
            </button>
          )}
          <span className="grow" />
          <TextLink onClick={onClose}>
            Keep the task
          </TextLink>
          <button type="button" className="button danger" disabled={busy || (workAtRisk && !discard)} onClick={() => void cancel()}>
            Cancel task
          </button>
        </>
      }
    >
      <ul className="bullets">
        {task.agent_running && <li>The agent at work on it is stopped.</li>}
        {task.worktree ? <li>Its worktree is removed.</li> : <li>It has no worktree yet, so nothing is removed.</li>}
        {task.branch && (
          <li>
            Its branch <code>{task.branch}</code> is kept, so committed work can be recovered.
          </li>
        )}
        <li>{task.pull_request_url ? "Its pull request is closed." : "It has no pull request to close."}</li>
      </ul>
      {workAtRisk && (
        <div className="notice danger" role="alert">
          <p className="strong">The worktree has uncommitted work. Cancelling deletes it.</p>
          <p>Open the worktree to commit what you want to keep, or discard it.</p>
          <label className="check">
            <input type="checkbox" checked={discard} onChange={(event) => setDiscard(event.target.checked)} />
            <span>Discard the uncommitted work</span>
          </label>
        </div>
      )}
    </Dialog>
  );
}
