import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { sampleBoard } from "./sample";

/** Who makes a task's next move. Decided by the core. */
export type WaitsOn = "human" | "reviewer" | "agent" | "factory" | "nobody";

/** A task as the core shows it. Mirrors the core's TaskView. */
export interface Task {
  slug: string;
  description: string;
  phase: string;
  needs_human: string | null;
  failed_gates: number;
  round_cap: number | null;
  reported: string | null;
  pull_request_url: string | null;
  worktree: string | null;
  branch: string | null;
  waits_on: WaitsOn;
  note: string | null;
  /** What a human wrote, beyond their answers, when they last resumed the task. */
  comment: string | null;
  next_steps: string[];
  updated_at: string;
}

export interface ProjectBoard {
  name: string;
  repository: string;
  tasks: Task[];
  error: string | null;
}

export interface Board {
  /** Every phase, in the order a task goes through them. */
  phases: string[];
  projects: ProjectBoard[];
}

/** Outside the app's window (a browser on the dev server) there is no back
 * end, so the board is a fixed sample. */
const inApp = isTauri();

export function showBoard(): Promise<Board> {
  return inApp ? invoke<Board>("show_board") : Promise.resolve(sampleBoard);
}

/** Calls `onChange` whenever a task changed on disk. Returns how to stop. */
export function onBoardChanged(onChange: () => void): () => void {
  if (!inApp) {
    return () => {};
  }
  const stop = listen("board-changed", onChange);
  return () => {
    stop.then((unlisten) => unlisten());
  };
}
