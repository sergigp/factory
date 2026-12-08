import { Refusal, type RefusalCode } from "../api/factory";
import type { RefusalNotice } from "./app-context";
import { messageOf } from "../shared/error-message";

const OWN_WORDS: Record<RefusalCode, string> = {
  "work-would-be-lost": "The task's worktree has uncommitted work that would be lost.",
  "pull-request-not-merged": "The pull request is not merged yet. Merge it on GitHub, then close the task.",
  "already-exists": "A task with that short name already exists. Pick another name.",
  "human-route-required": "The pull request still needs a person.",
};

/** A refusal in the app's words when it knows which one it is; otherwise
 * the factory's message, as it is. */
export function refusalNotice(error: unknown): RefusalNotice {
  if (error instanceof Refusal && error.code) {
    return { title: OWN_WORDS[error.code], detail: undefined };
  }
  return { title: "The factory refused", detail: messageOf(error) };
}
