import { useState } from "react";
import { Refusal, type Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { openOutside } from "../app/open-outside";
import { approveLabel, useApproval } from "../app/use-approval";
import { messageOf } from "../shared/error-message";

/** "Open pull request", opening it outside the app. */
export function OpenPullRequest({ task }: { task: Task }) {
  const app = useApp();
  return (
    <button type="button" className="button compact" onClick={() => void openOutside(task.pull_request_url ?? "").catch((error) => app.notify(messageOf(error)))}>
      Open pull request
    </button>
  );
}

/** "Open pull request" and "Close if merged", for a task the factory could not close. */
export function PublishedActions({ task }: { task: Task }) {
  const app = useApp();
  const factory = useFactory();
  const [checking, setChecking] = useState(false);

  /** The factory only closes a task whose pull request is merged. "Not
   * yet" is an answer here, not an error. */
  const close = async () => {
    setChecking(true);
    try {
      await factory.close(app.project, task.slug);
      app.notify("Pull request merged. Task closed.");
    } catch (error) {
      if (error instanceof Refusal && error.code === "pull-request-not-merged") {
        app.notify("Not merged yet. Merge the pull request on GitHub, then close the task.");
      } else {
        await app.act(() => {
          throw error;
        });
      }
    } finally {
      setChecking(false);
    }
  };

  return (
    <>
      <OpenPullRequest task={task} />
      <button type="button" className="button compact" disabled={checking} onClick={() => void close()}>
        {checking ? "Checking the pull request…" : "Close if merged"}
      </button>
    </>
  );
}

/** Disabled once clicked: the merge waits for the next watch of the pull request. */
export function ApproveButton({ task, label, primary }: { task: Task; label: string; primary: boolean }) {
  const { state, approve } = useApproval(task);
  return (
    <button type="button" className={`button${primary ? " primary" : ""}`} disabled={state !== "idle"} onClick={() => void approve()}>
      {approveLabel(state, label)}
    </button>
  );
}
