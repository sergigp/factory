# Tasks

## Walking skeleton

- [x] Create every signature of design.md's `## Types & Signatures` with trivial bodies, wired but not yet used for new behaviour: in `apps/desktop/src/board/task-text.ts` `agentStatus`, `moveTone`, `slugAndBranch`, `nextWaiting`, `SessionRow`/`sessionRow`, `HistoryLine`/`historyLine` (bodies returning today's behaviour: `historyLine` → `{ text: historySentence(entry), log: undefined }`, `sessionRow` → today's "<Phase> · running|<outcome words>" with `failed: false`, `nextWaiting` → today's `next` logic, `slugAndBranch` → today's "<slug> · branch <branch>", `moveTone` → "human"); new `apps/desktop/src/task/plan-files.ts` with `listedPlanFiles` (returns the files as given) and `openingPlanFile` (the first); the private `Move` box in `TaskAside.tsx` used by the existing boxes with `tone` "human". Done when `npm --prefix apps/desktop run typecheck` passes and `scripts/run-tests.sh --web` passes with no test changed.

## Behaviour

- [x] `it("should show only the status line's time on a card")` (`board/TaskCard.test.tsx`): drop the "<n> min ago" line from non-backlog cards; backlog keeps "Added <ago>", closed/cancelled their date.
- [x] `it("should head a card without trailing punctuation, the description as tooltip")` (`board/TaskCard.test.tsx`): card title button gets `title={task.description}`, text from `taskHeading`; `.card-title` clamps to 2 lines in `App.css`.
- [x] `it("should head a task without trailing punctuation")` (`board/task-text.test.ts`): `taskHeading` trims trailing whitespace, ",", ":" and ";".
- [x] `it("should tag a cancelled card")` (`board/TaskCard.test.tsx`): a "Cancelled" tag beside the title in a `.card-head` row, the card quieter (`.card-cancelled`), date line kept; `.card-head`, `.card-cancelled` and `.tag` in `App.css`.
- [x] `it("should head a waiting card without trailing punctuation, the description as tooltip")` (`board/WaitingStrip.test.tsx`): title from `taskHeading` with the description as tooltip; `.strip-cards` columns at most 420px in `App.css`.
- [x] `it("should not say where the task stands in the top bar")` (`task/TaskScreen.test.tsx`): `TaskTitle` shows the heading only; update the existing tests that read the status from `.topbar span`.
- [x] `it("should not head the overview with the status line")` (`task/TaskScreen.test.tsx`): remove the overview's `<h1>` and its "This page updates…" line; update the existing "should show where a task stands while an agent works on it" test to read them from the side's box.
- [x] `it("should hide Next waiting if no other task waits")` (`task/TaskScreen.test.tsx`): the button reads "Next waiting" and shows only when `nextWaiting` finds a task; the existing walk tests click "Next waiting".
- [x] `it("should find the next waiting task, wrapping to the first")` (`board/task-text.test.ts`).
- [x] `it("should find no next waiting task if no other task waits")` (`board/task-text.test.ts`).
- [x] `it("should say an agent is at work beside the task")` (`task/TaskAside.test.tsx`): new box for need "agent" with `agentStatus(task)` and "This page updates when the agent is done.", tone from `moveTone`.
- [x] `it("should say a queued task in the neutral tone")` (`board/task-text.test.ts`): `statusOf` gives queued the "neutral" tone (the phase chip follows).
- [x] `it("should tone the side's box by whose move it is")` (`board/task-text.test.ts`): `moveTone` for every need; `Move` styles "agent" as `move move-agent` and "neutral" as `move move-neutral`, both in `App.css`.
- [x] `it("should say a task waits for the usage limit beside the task")` (`task/TaskAside.test.tsx`): new box for need "limited".
- [x] `it("should show the slug once if the branch is named like it")` (`task/TaskAside.test.tsx`): side uses `slugAndBranch`; update the existing details test.
- [x] `it("should show the branch if it is named otherwise")` (`task/TaskAside.test.tsx`).
- [x] `it("should name the branch only if it differs from the slug")` (`board/task-text.test.ts`).
- [x] `it("should open the log of a history entry")` (`task/TaskAside.test.tsx`): history renders `historyLine` text plus an "Open log" button that opens the log dialog on the named log.
- [x] `it("should split the log out of a history entry")` (`board/task-text.test.ts`).
- [x] `it("should leave a history entry without a log whole")` (`board/task-text.test.ts`).
- [x] `it("should date a history entry from another day")` (`task/TaskAside.test.tsx`): the time column (`.history .when`) no longer cuts "3 Dec 14:50".
- [ ] `it("should say a session that reported nothing failed")` (`task/ChecksPanel.test.tsx`): `Sessions` renders `sessionRow`, `tone-danger` when failed; update the existing rows that read "reported nothing".
- [ ] `it("should word a session that reported nothing as failed")` (`board/task-text.test.ts`).
- [ ] `it("should word a session at the usage limit as stopped")` (`board/task-text.test.ts`).
- [ ] `it("should word a session that reported or runs as before")` (`board/task-text.test.ts`).
- [ ] `it("should open the plan on its proposal")` (`task/PlanViewer.test.tsx`): initial selection from `openingPlanFile`.
- [ ] `it("should open on proposal.md if it is listed")` (`task/plan-files.test.ts`).
- [ ] `it("should open on the first listed file if there is no proposal")` (`task/plan-files.test.ts`).
- [ ] `it("should list only the markdown files of a plan")` (`task/PlanViewer.test.tsx`): the viewer lists `listedPlanFiles`; remove the non-markdown `<pre>` branch and the existing `.openspec.yaml` test that relied on it.
- [ ] `it("should list only markdown files that are not hidden")` (`task/plan-files.test.ts`).

## End to end

- [ ] `e2e-tests/tests/cancel.spec.js`: in "a task whose agent is at work is cancelled from its screen and shows in Closed", assert the Closed card shows the "Cancelled" tag beside "Add due dates". Passes with `scripts/run-tests.sh --e2e`.

## Verification

- [ ] Sample data for the browser checks in `apps/desktop/src/api/fake-seed.ts`, keeping existing tests green: a task queued for an agent, one with an agent at work, a history entry `agent stalled` whose note ends "; its log is /home/me/.factory/factory/tasks/<slug>/logs/agents/20261201T115800Z-building.jsonl" from yesterday, a `.openspec.yaml` first in a plan's files, a task whose description ends in ",", and a task whose branch equals its slug. Done when `scripts/run-tests.sh --web` passes.
- [ ] Run `scripts/run-tests.sh --lint`, `cargo build` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), board: run `VITE_FACTORY=fake npm --prefix apps/desktop run dev` and open it with the Playwright MCP browser at 1400px wide. Assert: the queued card's status has the neutral colour (computed `color` = `--neutral`) and the running one the agent's blue; no card but backlog shows "min ago"; the long title's button is 2 lines high at most (computed `-webkit-line-clamp: 2`); a strip card with one waiting task is 420px wide; the cancelled card shows the "Cancelled" tag and has lower opacity than a closed card; a title ending in "," shows without it and its `title` holds the description. Save a screenshot of the board.
- [ ] Manual (agent), task screen, same app: open the queued task: no status in the top bar, no status `<h1>`, the side's box "Waiting for an agent" with a neutral border; open the running task: the side's box "Agent is building" in blue; open the blocked `shell-completions` task: its session row reads "Building · Failed: exited with status 1" in the danger colour, the stalled history entry shows no "/home/" path, "Open log" opens the "Agent session" dialog, yesterday's entries show their date on one line; the details read the slug once; a ready-to-build task's plan opens on `proposal.md` and lists no `.openspec.yaml`; "Next waiting" shows when another task waits and not when none other does. Save a screenshot of a task screen.
