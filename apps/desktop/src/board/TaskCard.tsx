import { openUrl } from "@tauri-apps/plugin-opener";
import { isTauri } from "@tauri-apps/api/core";
import type { Task } from "../api/board";
import { waitsOnLabel } from "./text";

function open(url: string) {
  if (isTauri()) {
    openUrl(url);
  } else {
    window.open(url, "_blank");
  }
}

export function TaskCard({ task }: { task: Task }) {
  const label = waitsOnLabel[task.waits_on];
  return (
    <article className={`card waits-${task.waits_on}`}>
      <p className="card-description">{task.description}</p>
      <p className="card-slug">{task.slug}</p>
      {task.needs_human && <p className="card-reason">{task.needs_human}</p>}
      <footer className="card-footer">
        {label && <span className={`badge badge-${task.waits_on}`}>{label}</span>}
        {task.round_cap !== null && task.failed_gates > 0 && (
          <span className="badge badge-rounds" title="Failed gate rounds">
            {task.failed_gates} failed
          </span>
        )}
        {task.pull_request_url && (
          <button
            className="link"
            onClick={() => open(task.pull_request_url as string)}
          >
            Pull request
          </button>
        )}
      </footer>
    </article>
  );
}
