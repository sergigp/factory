import type { AgentSession, Task } from "../api/factory";
import { settle, type FakeTask } from "../api/fake-task";
import { aTask } from "./task-builder";

/** A task of the fake factory: `aTask` with `task`'s fields, nothing
 * happened to it yet, and what the fake keeps (questions, sessions,
 * history…) as `extra` says. What the factory derives (who it waits on,
 * open questions…) follows from them. */
export function aFakeTask(task: Partial<Task> = {}, extra: Partial<Omit<FakeTask, "task">> = {}): FakeTask {
  return settle({
    task: aTask(task),
    questions: [],
    findings: [],
    history: [],
    plan_files: [],
    sessions: [],
    attachments: [],
    images: {},
    run_failures: [],
    uncommitted_files: 0,
    pull_request_merged: false,
    asked: false,
    audited: false,
    ...extra,
  });
}

/** An agent's session that ended, done; `overrides` say what differs. */
export function aSession(overrides: Partial<AgentSession> = {}): AgentSession {
  return {
    at: "2026-12-04T10:00:00.000Z",
    phase: "planning",
    log: "logs/20261204T100000-planning.jsonl",
    ended: "the agent ended",
    seconds: 600,
    outcome: "done",
    usage: undefined,
    ...overrides,
  };
}
