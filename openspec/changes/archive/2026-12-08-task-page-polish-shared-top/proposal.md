## Why

The task screen drifts from its redesign: its own "‹ Board · factory" bar instead of the board's top bar, uneven spacing, a document list unlike the design, actions split between buttons and red links (with the route switch under "Actions"), a closed task that says "Closed" three times, and a merged task whose plan disappears because its OpenSpec change was archived when the pull request merged. The targets are `task-running-design.png`, `task-needsyou-design.png`, `task-closed-design.png` and `task-backlog-design.png` (task attachments).

## What Changes

- **Top bar**: the board's shared top bar with the **Board** tab current; under it, at the top of the main column, a breadcrumb "‹ Board / #n" ("‹ Archive / #n" from the Archive). **BREAKING** (UI): the old "‹ Board · factory" bar and its "<i> of <n> waiting on you · Next ›" walk are gone.
- **Spacing**, the same in every state: main column, documents (208px list, 24px gap, card), document card and its header, state card (4px top border in its state's colour), 340px sidebar, section headings.
- **Document list** as in the design: small grey uppercase group headings, 32px rows with tabular counts, muted counts coloured only when they matter (amber open question, red failing check, green done/passed/merged, grey "none", "none yet", "after planning", "not found"), the selected row a white card. The backlog shows the list too (Your request, Proposal "after planning", Activity). A new **Route** row under Decisions opens the route, its reasons, complexity and the switch.
- **Sidebar header**: `#n` muted, the title, then the phase label and the status ("✓ merged 7 Dec", "✕ cancelled 6 Dec" for ended tasks). No slug.
- **Actions**: one block at the bottom of the sidebar with 34px buttons: **Open in VS Code** and **Cancel task** (side by side; Cancel alone at full width without a worktree) for every live task, **Delete task** alone for the backlog, no block for closed or cancelled tasks. Cancel and Delete are outlined in red. **BREAKING** (UI): "Copy into a new task" and "Remove record" are dropped, and the route switch moves to the Route document.
- **Closed state**: a closed card ("✓ Merged · 7 Dec 16:30 · squashed into main · worktree and branch removed" + "Open PR", or "✕ Cancelled · by you · 6 Dec · branch kept", from a new task field `kept_branch` the server sends when a cancel removed the worktree and kept the branch) with agent time, cost and findings; Phases with every phase done and the Closed/Cancelled row dated, none current; Cost "total". Phase moves in the side's Activity show both phase labels.
- **Plan of a closed task**: `GET …/plan` falls back to the change's archive (in the worktree, else on the base branch through git from the main checkout) or, for a cancelled task, to the change on its kept branch, fetching `origin <base>` when no local reference has it (a merge the main checkout has not fetched yet), and says where it read it (`source`). The plan documents say so in one muted line; when nothing is found the Plan rows show greyed "not found".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-task-screen`: frame, layout, document list and counts, side header, actions, route, closed state card, phases, cost, plan documents of an ended task.
- `http-api`: the task plan route reads an archived or committed plan and says where it read it.

## Complexity

**Level:** medium · one screen reworked in many small places, plus a new git-backed port on the server for the archived plan.

## Evidence

Screenshots of the task screen in a headless browser (`npm run dev:fake` with a seeded merged task, or `factory serve` over a seeded FACTORY_HOME) next to each design: running, needs you, closed (merged, with the plan read from the archive) and backlog; plus a cancelled task. A `curl` of `GET …/plan` on a merged task showing `source`.

## Manual checks for the reviewer

- Compare the four states with the attached designs side by side: spacing, weights and colours are visual judgement no tool asserts.
