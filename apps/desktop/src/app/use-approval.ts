import { useSyncExternalStore } from "react";
import { useFactory } from "./factory-context";
import type { Task } from "../api/factory";
import { useApp } from "./app-context";

/** The approvals sent or being sent, by project, slug and the task's
 * `updated_at`: an approval only posts `/approve`, and the task changes
 * when the next watch of its pull request sees it, up to a minute later.
 * A task that changes since (a new round) can be approved again. Shared,
 * so the board card and the task screen agree. */
const approvals = new Map<string, "sending" | "sent">();
const listeners = new Set<() => void>();

/** What happened to the approval of the task, and the move that sends it. */
export function useApproval(task: Task): { state: "idle" | "sending" | "sent"; approve: () => Promise<void> } {
  const app = useApp();
  const factory = useFactory();
  const key = `${app.project}/${task.slug}@${task.updated_at}`;
  const state = useSyncExternalStore(subscribe, () => approvals.get(key) ?? "idle");

  const approve = async () => {
    if (approvals.has(key)) {
      return;
    }
    set(key, "sending");
    const sent = await app.act(() => factory.approve(app.project, task.slug));
    set(key, sent ? "sent" : undefined);
    if (sent) {
      app.notify("Approved. The factory merges it at its next check of the pull request, within a minute.");
    }
  };

  return { state, approve };
}

/** The label of an approve button: `idle` while it can be clicked. */
export function approveLabel(state: "idle" | "sending" | "sent", idle: string): string {
  switch (state) {
    case "sending":
      return "Approving…";
    case "sent":
      return "Approved, merging soon";
    case "idle":
      return idle;
  }
}

/** Tests only: forgets every approval. */
export function forgetApprovals(): void {
  approvals.clear();
}

function set(key: string, state: "sending" | "sent" | undefined): void {
  if (state === undefined) {
    approvals.delete(key);
  } else {
    approvals.set(key, state);
  }
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
