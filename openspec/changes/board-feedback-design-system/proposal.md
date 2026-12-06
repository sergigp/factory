# Proposal

## Why

Using the redesigned board (#52–#55) showed three problems: every phase label is grey, pull request links look like default browser links, and Activity rows are crowded with titles and say "Moved here" instead of where a task went. The board must also follow the "Factory design system" (the tokens of `apps/desktop/src/App.css`). One pull request, section 1 (the feedback) committed before section 2 (the alignment).

## What Changes

Section 1, the feedback:
- Phase labels show their own phase's colour pair everywhere (board, Activity, task screen). Cause: the generic `.badge` rule (finding severities) comes later in `App.css` with the same specificity and paints every phase label in the backlog pair.
- One shared text-link look (`--link`, 12px, regular weight, underlined on hover only) for every text link: PR links, Open task, Full log, See what failed, Open PR, Review plan, Earlier activity, Whole queue, Archive, Settings, and the task screen's links. The PR link gets the GitHub mark.
- Activity rows show the time, the task number (the title as a tooltip), the phase label and what happened; no title. A phase move reads "Verification → Publishing", each name in its phase's text colour, in place of "Moved here".

Section 2, the alignment with the design system:
- Needs you cards: one primary button; the second move is a text link. A stuck agent reads "Agent stuck: 3 failed builds (lint) · gave up 20 m ago" with "Retry" as the primary button and "See what failed" as the link.
- Done today: a "Merged" label for a merged task and the PR link with the GitHub mark; nothing extra for a cancelled task.
- Top bar: the "Agents at work" list goes (Running shows them); the summary, project menu, Archive, Settings and "+ New task" stay.
- Phase labels sit first in every row in a fixed-width column, so phases line up.
- Times read the design's way everywhere the shared formatters are used: "<1 m", "23 m", "1 h 5 m", "12 m ago", "in 4 h 0 m", "3 d 8 h", "In this phase: 1 h 5 m".
- `App.css` uses only tokens for colours, type sizes, weights, radii, shadows and spacing outside the design library; a test keeps it so. The queue's drop line uses `--link`, not a phase colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: top bar without "Agents at work"; the time formats; one look for text links.
- `desktop-board-sections`: phase labels in their colours and in a column; Needs you cards with one primary button and the stuck-agent line; Running card time; Done today's "Merged" label; PR links with the GitHub mark.
- `desktop-board-activity`: rows without the title; phase moves as transitions.
- `desktop-claude-usage`: reset durations in the design's format.
- `desktop-task-screen`: the time formats of the Logs tab, the phase time and the usage.
- `desktop-task-activity`: a running session's time in the design's format.

## Complexity

**Level:** high · two sections in one PR: three bug fixes, a dozen small board changes, time formats across board and task screen, and a sweep of ~80 spacing and radius values in `App.css`.

## Evidence

Before/after screenshots of the board from the running app over the fake factory (`npm run dev:fake`), at 1440 px: the phase labels of every section, the PR links (Pull requests, Done today), the Activity column (a phase move and a needs-you row), a Needs you card of a stuck agent, and the top bar. The list of `App.css` values that had no exact token and what each became. A note of what changed against the "Factory board" canvas (Done today's "Merged" label and PR link with the GitHub mark) so the canvas can be updated. A "Decided for you" note in the PR description: a stuck card counts failed builds/rounds only when the round cap blocked the task; any other block (an agent asking for help, a lost worktree) shows its own reason, even after failed gates (verification finding F1, left to the agent by the human).

## Manual checks for the reviewer

- The Tauri window (WebKit) draws the phase colours, the links and the GitHub mark as the headless Chromium did: no tool here drives the native window.
- Visual judgement of the board against the "Factory board" canvas, which an agent cannot open (it needs a signed-in browser).
