## Review

- The board's feedback is fixed and the board follows the design system: phase labels in their own colours, one text-link look, Activity rows as "12:20 #12 [Building] Ready to build → Building" with no title, Needs you cards with one primary button, Done today with a "Merged" label and a PR link with the GitHub mark, no "Agents at work", times as "5 m" / "1 h 5 m", `App.css` on tokens only.
- One PR (answer Q1): section 1 (phase colours, links, Activity) is built and committed first, section 2 after it.
- Grey chips: the generic `.badge` rule (finding severities, `App.css` after the phase rules, same specificity) sets the backlog pair on every badge; fix it at the cause by making the generic rule neutral and scoping it to findings (`.badge.severity-*`), not by raising the phase rules' specificity.
- One `.link` style and a `TextLink` primitive (a `<button>`) for in-app links; `PullRequestLink` stays an `<a>` with the same class; `.link-button`, `.pr-link` and the per-place `.link` overrides are removed.
- Activity: `from`/`to` are already on history entries, so no API change; the badge stays the phase moved to (assumption), a move reads "<From> → <To>" in phase text colours, the title moves to the row's tooltip.
- Needs you: main move = primary button, secondary = text link; a stuck agent's primary is "Retry" and its line "Agent stuck: 3 failed builds (lint) · gave up 20 m ago" (n failed gates and the failed checks only when `blocked` starts with "round cap reached"; "rounds" outside building; any other block, or a round cap with no failed gate, shows the blocked reason without checks, so a needs-human or lost-worktree block after a failed gate is not read as a failed build — keying on the core's "round cap reached" prefix, not on `failed_gates > 0`, as `waiting-notification.ts` already does).
- Done today (answer Q3): neutral "Merged" label + `PullRequestLink` with the GitHub mark (on every PR link, its accessible name unchanged "PR #n ↗"); nothing beside a cancelled task, the badge says it. The PR also lists the canvas change, since an agent cannot edit the claude.ai artifact.
- Top bar (answer Q4): "Agents at work" removed; the Archive link already shipped with #55 (the branch was fast-forwarded onto it), so it works instead of being a broken link. Claude usage widget stays above Activity (answer Q2).
- Times (answer Q5): the shared formatters change, board and task screen alike: "<1 m", "23 m", "1 h 5 m", "12 m ago", "4 h 0 m", "3 d 8 h", "In this phase: 1 h 5 m"; the seconds durations ("1m 15s") of sessions, transcript and notifications stay (assumption: the design rule names minutes and hours only).
- Tokens: colours, type sizes, weights, radii, shadows and padding/margin/gap > 2 px use tokens (closest one when none matches; listed in `token-map.md` for the PR); layout sizes (widths, heights, 1–2 px hairlines) stay; a test guards it. Pills (`999px`) become `--radius-m`; the queue drop line uses `--link`, not `--phase-building-text`.
- New/changed types: `TextLink`, `PhaseMove`, `ActivityWhat`, `ActivityRow`, `NeedsYouCard`, `NeedsYouAction`; removed `agentsAtWork`, `endedText`. No storage, API or CLI change. Out of scope: the CLI's and server's own time formats, Archive layout, new tokens.
- Assumptions: backlog tasks are the design's "drafts"; the task screen's details show the PR as a `PullRequestLink` (its spec already said so) while its move-box "Open pull request" buttons stay buttons. Risks: only a real browser proves colours and link looks (headless checks below); spacing may shift by a few px where no token matches.
- Decided while building: the task screen's "Phase" label is a `PhaseBadge` in its phase's colours (as the brief, proposal and tasks say), not the tone pill; the standing `desktop-task-screen` requirement "Phase beside the task" still says "coloured by the tone" and this change has no delta for it.
- Decided in verification: Done today's "Merged" label shows only for a closed task (`phase === "closed" && wasMerged`) in its own `.merged-label` class, not on `wasMerged` alone with `.label`, so a cancelled task stays badge-only as its spec says.
- Revised after verification (F1, human: "make your decision"): the failed-gate count shows only for a round-cap block, not whenever `failed_gates > 0`; the fake seed's stuck build carries the core's real round-cap reason.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/ui/TextLink.tsx
type TextLinkProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, "type" | "className"> & {
  /** Failure red, for a link that cancels or removes. */
  readonly tone?: "danger";
};
/** An in-app text link: a button with the one link look. */
export function TextLink(props: TextLinkProps): ReactElement;
```

```ts
// apps/desktop/src/ui/PhaseMove.tsx
/** "Verification → Publishing", each name in its phase's text colour. */
export function PhaseMove({ from, to }: { from: Phase; to: Phase }): ReactElement;
```

```ts
// apps/desktop/src/board/activity-rows.ts
export type ActivityWhat =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "move"; readonly from: Phase; readonly to: Phase };

export interface ActivityRow {
  readonly at: string;
  readonly number: number | undefined;
  /** The task's title, or its slug: the row's tooltip, never shown in the row. */
  readonly title: string;
  readonly phase: Phase;
  readonly what: ActivityWhat; // replaces `text`
}
```

```ts
// apps/desktop/src/board/needs-you.ts
export interface NeedsYouAction {
  readonly move: NeedsYouMove;
  readonly label: string;
}

export interface NeedsYouCard {
  /** "<why> · waiting <t>" or "Agent stuck: <why>[ (<checks>)] · gave up <ago>". */
  readonly line: string;
  readonly failure: boolean;
  readonly longWait: boolean;
  /** The card's one primary button. */
  readonly primary: NeedsYouAction | undefined; // with `secondary`, replaces `moves`
  /** A text link. */
  readonly secondary: NeedsYouAction | undefined;
}
```

```ts
// apps/desktop/src/board/task-text.ts      — agentsAtWork removed
// apps/desktop/src/board/ended-text.ts     — endedText removed; wasMerged(task: Task): boolean stays
// apps/desktop/src/board/PullRequestLink.tsx — same signature; renders the GitHub mark (aria-hidden) before "PR #n ↗", class "link"
// apps/desktop/src/app/time.ts             — same signatures; ago, elapsed, lasted, timeInPhase, untilText return the design's format
```

## Call Stack

Activity row:
1. `ActivityColumn({ project })` → `useActivity(project)` → entries
2. per entry: `activityRow(entry)` → `{ at, number, title, phase, what }`
   - history: `historyWhat(entry)`: needs-human / plan-gap / round cap / gate failed texts → `from !== to` → `{ kind: "move", from, to }` → closed / cancelled text → `historySentence(...)`
3. render `<button className="feed-row" title={row.title}>`: `timeOfDay(row.at)`, `#number`, `<PhaseBadge phase={row.phase} />`, `what.kind === "move" ? <PhaseMove from to /> : what.text`

Needs you card:
1. `NeedsYouSection` → `needsYouCard(task, readiness, now)` → `{ line, primary, secondary }`
   - blocked: `Agent stuck: ${stuckWhy(task)} · gave up ${ago(task.updated_at, now)}`, primary `retry`, secondary `see-what-failed`
   - `stuckWhy(task)`: `isRoundCap(task.blocked) && task.failed_gates > 0` → `count(failed_gates, "failed build" | "failed round")` + ` (${failed_checks})` when set; otherwise `task.blocked ?? ""`
2. render `<PhaseBadge>`, title, line, `<button className="button primary">` for `primary`, `<TextLink>` for `secondary` → `makeMove(app, task, move)`

Done today row:
1. `DoneTodaySection({ tasks })` → per task: `<PhaseBadge>`, `<TaskTitle>`, `task.phase === "closed" && wasMerged(task) && <span className="merged-label">Merged</span>`, `<PullRequestLink url={task.pull_request_url} />`, `timeOfDay(task.updated_at)`

## Test Plan

### 1. Through the entry point (component tests)

Phase labels in their phase's colours (section 1)
- `ui/PhaseBadge.test.tsx` `it("should label every phase with its name and its own colours")`: for every phase (`PHASES` and `cancelled`), the badge reads `phaseLabel(phase)` and carries `badge-<phase>`; no two phases share a class.

One text-link look, PR links with the GitHub mark (section 1)
- `board/PullRequestsSection.test.tsx` `it("should show the pull request link with the GitHub mark")`: link "PR #48 ↗" (name unchanged) holds an `aria-hidden` svg before its text and has the shared link class.
- `board/PullRequestsSection.test.tsx` `it("should open the pull request from its link")` (kept).
- `task/TaskAside.test.tsx` `it("should link the pull request in the task details")`: a task with `pull_request_url` …/pull/53 shows the link "PR #53 ↗", and no raw URL line.
- `board/RunningSection.test.tsx` `it("should open the task from its card")` and `it("should open the full log")` (kept, now through `TextLink`).

Activity rows: number, phase, what happened (section 1)
- `board/ActivityColumn.test.tsx` `it("should show the number, phase and what happened without the title")`: the first row reads "<hh:mm> #<n> <Phase> <what>" and contains no task title.
- `board/ActivityColumn.test.tsx` `it("should show the task's title as the row's tooltip")`: a row's `title` is the task's title; its slug when it has none.
- `board/ActivityColumn.test.tsx` `it("should show a phase move in each phase's colour")`: a move row shows "Ready to build → Building", "Ready to build" carrying `phase-text-ready-to-build` and "Building" `phase-text-building`.
- `board/ActivityColumn.test.tsx` `it("should show a new entry when the factory changes")` (updated): after planning `archive-done-todos`, a row reads "#<n> Planning Backlog → Planning".
- `board/ActivityColumn.test.tsx` `it("should list the activity newest first whatever order it is read in")` (updated: compares tooltips, not `.feed-title`).

Needs you: one primary button, stuck agents (section 2)
- `board/NeedsYouSection.test.tsx` `it("should build a task ready to build")` (updated): "Build" is the only primary button; "Review plan" is a link-styled button that opens the task.
- `board/NeedsYouSection.test.tsx` `it("should open the pull request of a review waiting for approval")` (updated): "Approve and merge" primary, "Open PR #42 ↗" link opens the URL outside.
- `board/NeedsYouSection.test.tsx` `it("should show a stuck agent with retry as the main move")` (replaces "should show a failed run as a failure with see what failed and retry"): failure card reads "Agent stuck: 3 failed builds (lint) · gave up <t> ago", "Retry" primary, "See what failed" link opens the task.
- `board/NeedsYouSection.test.tsx` `it("should resume a failed run with nothing answered on retry")` (kept).

Done today: Merged label and PR link (section 2)
- `board/DoneTodaySection.test.tsx` `it("should label a merged task and link its pull request")` (replaces "should say merged beside…"): row shows "Closed", "Merged", link "PR #41 ↗" with the GitHub mark, a time.
- `board/DoneTodaySection.test.tsx` `it("should link the pull request of a closed task")` (updated): no "Merged" label when the state is `closed`.
- `board/DoneTodaySection.test.tsx` `it("should show only the badge for a cancelled task")` (replaces "should say nothing beside a cancelled task"): no label, no link, no "✕ cancelled".

Top bar without agents at work (section 2)
- `board/Board.test.tsx` `it("should not list the agents at work in the top bar")` (replaces "should show the agents at work…" and "should say no agent is at work"): no "Agents at work" list, no "No agent at work", while Running shows the agent.
- `board/Board.test.tsx` `it("should offer the project menu, Settings and New task and no Queue button")` (kept: "todo-cli", "Archive", "Settings", "New task").

Times in the design's format (section 2)
- `board/RunningSection.test.tsx` `it("should show a running task's progress, time and title")` (updated): "21 m".
- `board/NeedsYouSection.test.tsx` `it("should offer to answer the questions of a task")` (updated): "· waiting <n> m".
- `task/TaskAside.test.tsx` existing usage and phase-time tests (updated): "12 m", "1 h 5 m", "In this phase: 25 m".
- `board/Board.test.tsx` `it("should show both claude usage windows above the activity")` (updated): "in <h> h <m> m".

### 3. Below the entry point (logic tests)

- `design-tokens.test.ts` (in `apps/desktop/src/`) `it("should draw every colour, size, weight, radius, shadow and spacing from the tokens")`: reads `App.css?raw`; outside `:root`, no hex/`rgb(`/`rgba(` colour, no px `font-size`, no numeric `font-weight`, no px `border-radius`, `box-shadow` only `none` or `var(--shadow-*)`, padding/margin/gap only tokens, `0`, `auto`, `1px`/`2px`; fails naming the rule. Supports: the token sweep.
- `board/activity-rows.test.ts` `it("should say a phase move as where the task went")` (replaces "should say moved here for a phase move"): `done` planning → ready-to-build is `{ kind: "move", from: "planning", to: "ready-to-build" }`, no title in `what`. Supports: Activity rows.
- `board/activity-rows.test.ts` `it("should say closed and cancelled moves as moves")` (replaces "should badge closed…"): merging → closed is a move with badge `closed`; closed → closed reads "Closed". Supports: Activity rows.
- `board/activity-rows.test.ts` existing text tests (updated to `what`): questions, findings, stopped, long note, plan gap. Supports: Activity rows.
- `board/needs-you.test.ts` `it("should say why and since when a task needs you, by need")` (updated to `primary`/`secondary` and "m"). Supports: Needs you.
- `board/needs-you.test.ts` `it("should say why an agent is stuck")`: blocked "round cap reached in building; gate failed: lint" with 3 failed gates and checks "lint" → "Agent stuck: 3 failed builds (lint) · gave up 20 m ago"; a round cap in verification with 2 → "2 failed rounds"; no failed gate → the blocked reason. Supports: Needs you.
- `board/needs-you.test.ts` `it("should show the blocked reason when the block is not the round cap")`: building, 1 failed gate, checks "lint", blocked "need an API token" → "Agent stuck: need an API token · gave up 20 m ago"; 2 failed gates, blocked "the task's worktree is missing" → "Agent stuck: the task's worktree is missing · gave up 20 m ago"; neither holds "failed build" or "(lint)". Supports: Needs you.
- `app/time.test.ts` updated: `it("should say elapsed times under a minute, in minutes and in hours")` → "<1 m", "23 m", "1 h 5 m"; `it("should say minutes for less than an hour ago")` → "12 m ago"; `it("should say the time in a phase in days, hours and minutes, leaving out zero parts")` → "1 m", "1 h 5 m", "2 d 3 h"; `it("should say how long until a reset")` → "42 m", "4 h 0 m", "3 d 8 h". Supports: Times.
- `board/claude-usage-widget.test.ts` updated lines ("in 4 h 0 m"). Supports: Times.
- `board/task-text.test.ts`: agents-at-work tests removed; status-line tests updated ("1 h 5 m", "40 m"). Supports: Top bar, Times.

### 4. End to end (`e2e-tests/`)

- `happy-path.spec.js` (updated step): the board's "Planning" badge has the planning ground and differs from a "Backlog" badge's (computed `background-color`); the activity row filter uses "Backlog → Planning" in place of "Moved here"; Done today shows "Merged" and the link "PR #<n> ↗".
- `build-progress.spec.js` (updated step): the Running card names the agent at work in place of the top bar's "Agents at work" list.
- `live-updates.spec.js` (updated step): the Running card reads "<1 m".
