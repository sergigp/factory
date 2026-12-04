# Design

## Review

- Cause: the running factory server predates `agent_started_at`, so the field is absent; `task-text.ts` checks `=== null`, so `undefined` reaches `elapsed()` and gives "NaN h NaN min".
- Fix in the board's text (one helper deciding whether the start is known), not at the HTTP boundary: it also covers a value that is present but not a valid time, and the fake factory needs no change.
- `elapsed()` stays as it is (session times always come with a valid `at`), not made to return null for every caller.
- Changed public type: `Task.agent_started_at` becomes optional (`?: string | null`), so the compiler shows every reader must handle an absent field.
- HTTP API, CLI and stored files: none. The server already sends the field; restarting an old server brings the elapsed time back.
- Out of scope: version checks between the board and the server; other fields an old server lacks.
- Assumption: with the start not known the board says the status without a time, as the spec already does for null, not "unknown" or a placeholder.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/api/factory.ts
export interface Task {
  // ...unchanged fields
  /** When the agent at work started its session; null while none runs,
   * absent from a factory server older than the field. */
  agent_started_at?: string | null;
}
```

```ts
// apps/desktop/src/board/task-text.ts
/** For how long the task's agent has worked ("23 min"), or null when its
 * start is not known: null, absent, or not a valid time. Private helper. */
function agentElapsed(task: Task, now: Date): string | null;
```

## Call Stack

- Board card: `TaskCard` → `statusOf(task, readiness, now, queued)` → case `"agent"` → `agentElapsed(task, now)` → `elapsed(task.agent_started_at, now)` only when the start parses; `null` → "Agent is <work>".
- Task screen heading: `TaskScreen` → `statusOf(...)` (same path).
- Logs tab: `LogsTab` → `schedulerLine(status, project, slug, task, now)` → `agentElapsed(task, now)`; `null` → "An agent is at work."

## Test Plan

1. Through the entry point (component tests)
   - `apps/desktop/src/board/TaskCard.test.tsx`
     - `it("should show a running agent without a time if the factory does not send when it started")`: a running building task with no `agent_started_at` key renders "Agent is building" and no text matching /NaN/.
   - `apps/desktop/src/task/LogsTab.test.tsx`
     - `it("should say an agent is at work if the factory does not send when it started")`: the same task with no `agent_started_at` key; the Logs tab starts with "An agent is at work.".
3. Below the entry point (logic tests)
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should leave the elapsed time out if the agent's start is not a valid time")`: `agent_started_at: "not a time"` → `statusOf(...).text` is "Agent is building" and `schedulerLine(...)` is `{ text: "An agent is at work.", danger: false }`.
4. End to end
   - `e2e-tests/tests/live-updates.spec.js`, step added to `the board follows an agent and another client without a reload`: after the card shows "Agent is planning", it reads exactly "Agent is planning · <1 min" (the real server's `agent_started_at` reaches the card).
