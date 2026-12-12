## Walking skeleton

- [x] Create `buildProgress` and `buildProgressText` in `apps/desktop/src/board/running-progress.ts` (returning `undefined` and `""`), `ProgressBar` in `apps/desktop/src/ui/ProgressBar.tsx` (rendering an empty track), and the private `opensTask` in `apps/desktop/src/board/RunningSection.tsx` (returning `false`), not yet used by the card. Done when `npm run build` in `apps/desktop` passes and `scripts/run-tests.sh --web` is green.

## Behaviour

- [x] A building card shows its progress as a bar and a task count: `buildProgress`, `buildProgressText`, `ProgressBar` and the card head; `.progress-bar` styles in `App.css` (tokens only). Tests: `should show a running task's progress, time and title`, `should show an empty bar before the first plan task is done`, `should show the round of a task without plan progress`, `should show the round of a building task without plan progress`; logic tests `should give the plan progress only while building`, `should write the task count`.
- [x] The whole card opens the task and "Open task" is gone: article `onClick` with `opensTask`, `.running-card` cursor and title underline on hover in `App.css`. Tests: `should open the task from anywhere on its card`, `should open the task from its card while the title is being named`, `should not show an open task link`, `should open the full log`, `should skip opening the task if the click ends a text selection`, `should skip opening the task from an opened image`.

## End to end

- [x] Update `e2e-tests/tests/build-progress.spec.js`: "1/3 tasks" with the "Plan progress" progressbar, open the task by clicking the card's "1/3 tasks", and no `/^\d+\/\d+ tasks$/` text after release.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all green.
- [ ] Progress bar in a real browser: start `npm run dev:fake` on a free port as the repository's CLAUDE.md says, open the board with the Playwright MCP browser, and assert the building Running card shows a filled "Plan progress" bar whose fill width matches done/total, with "<done>/<total> tasks" in the head, and a planning card (if seeded) shows "round N" with no bar; take a screenshot. Stop the server by port.
- [ ] Whole-card click in a real browser: on the same server, assert the card's computed cursor is `pointer`, click an empty spot of the card (its padding) and a live tail line, each opening the task screen; back on the board, click "Full log" and assert only the log dialog opens. Stop the server by port.
