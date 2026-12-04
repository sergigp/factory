# Design

## Review

- Status text from a pure `inProgressSummary(tasks)` in `board/task-text.ts`, not built in `Board.tsx`'s JSX; the in-progress phase list moves there with it.
- Breakdown as "(1 planning, 2 building)" in phase order, phases with none left out, "verifying" for verification; not phase labels ("1 Verification") nor a separate element per phase.
- Breakdown shown whenever ≥1 task is in progress, even with a single phase ("1 task in progress (1 building)"); "0 tasks in progress" has none.
- Project menu placed after the spacer, before "Settings" and "New task"; its list anchored `right: 0` so it does not overflow the window, not left-anchored as today.
- New/changed public types and ports: `inProgressSummary` (function only).
- HTTP API, CLI or stored-file format changes: none.
- Out of scope: the task screen's top bar, the window title "Factory", the project menu's own contents.
- Assumption: no end-to-end test; no user flow changes (switching project is the same click), and layout is checked in `## Verification` with a headless browser.
- Risk: on a phone (≤600px) the bar wraps; the menu then sits on the second line, still right-aligned.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/board/task-text.ts
/** "<n> task(s) in progress", plus "(<n> <phase>, …)" in phase order when any is. */
export function inProgressSummary(tasks: readonly Task[]): string;
```

```css
/* apps/desktop/src/App.css */
/* .brand removed; .menu-list: `left: 0` becomes `right: 0` */
```

## Call Stack

Board render (`apps/desktop/src/board/Board.tsx`):
1. `Board({ projects, project, onProject })` filters out cancelled tasks.
2. `<header className="topbar">`: `inProgressSummary(tasks)` when `tasks.length > 0` → cancelled link → `<span className="grow" />` → `ProjectMenu({ projects, current, scheduler, onSelect })` → "Settings" → "New task".

## Test Plan

1. Through the entry point (component tests, `apps/desktop/src/board/Board.test.tsx`):
   - `it("should count the tasks in progress by phase and the cancelled ones")` (replaces "should count the tasks in progress and the cancelled ones"): todo-cli fixture shows "5 tasks in progress (1 planning, 1 ready to build, 2 building, 1 verifying)" and a "2 cancelled" button.
   - `it("should show the status first and the project menu with the actions last")`: within the banner, no "Factory" text; the status, the "todo-cli" menu button, "Settings" and "New task" appear in that document order.
3. Below the entry point (logic tests, `apps/desktop/src/board/task-text.test.ts`), right after the first test above:
   - `it("should say how many tasks are in progress in each phase")`: tasks in every phase (backlog, planning, ready-to-build, verification, publishing ×2, published, closed, cancelled) → "5 tasks in progress (1 planning, 1 ready to build, 1 verifying, 2 publishing)".
   - `it("should say no task is in progress without a breakdown")`: only backlog and closed tasks → "0 tasks in progress".
   - `it("should say a single task in progress in the singular")`: one building task → "1 task in progress (1 building)".
