# App.css values with no exact token

Layout sizes (widths, heights) and 1–2 px hairlines stay by value.

| Kind | Was | Now | Where |
|---|---|---|---|
| radius | 3px | `--radius-s` (4px) | `.usage-bar`, `.usage-bar::-moz-meter-bar`, `.usage-bar::-webkit-meter-bar`, `.usage-bar::-webkit-meter-even-less-good-value` |
| radius | 6px | `--radius-m` (8px) | `.usage-paused` |
| radius | 999px | `--radius-m` (8px) | `.filter`, `.pill`, `.thumbnails .remove` |
| spacing | 3px | `--space-1` (4px) | `.filter` |
| spacing | 6px | `--space-1` (4px) | `.activity-attempts`, `.activity-day h3`, `.activity-list`, `.badge.badge-phase`, `.button`, `.choice`, `.markdown .diagram-failed`, `.markdown .diagram-tools`, `.markdown h4`, `.markdown ol`, `.markdown td`, `.menu-list`, `.plan-file`, `.running-card .agent-state`, `.stack`, `.table th`, `.tag`, `.transcript-entries`, `.transcript-tool .tool-detail`, `.usage`, `.who` |
| spacing | 9px | `--space-2` (8px) | `.button.tiny`, `.filter` |
| spacing | 10px | `--space-2` (8px) | `.activity-item`, `.badge.badge-phase`, `.choice`, `.dialog-box .refusal`, `.empty`, `.history li`, `.input`, `.markdown td`, `.menu-button`, `.menu-item`, `.move`, `.pill`, `.queue > li`, `.queue-row`, `.refusal`, `.section-header`, `.topbar`, `.who-step` |
| spacing | 14px | `--space-3` (12px) | `.button`, `.dialog-foot`, `.markdown`, `.markdown .diagram`, `.markdown h2`, `.markdown pre`, `.move`, `.notice`, `.output`, `.toast` |
| spacing | 18px | `--space-4` (16px) | `.bullets`, `.form`, `.missing` |
| spacing | 28px | `--space-6` (24px) | `.form`, `.markdown`, `.pad` |
| spacing | 32px | `--space-6` (24px) | `.empty` |
| spacing | 40px | `--space-6` (24px) | `.form`, `.markdown`, `.pad`, `.path`, `.tabs` |

Also:

- `.choice.chosen`: `padding: 5px 11px` + 2px border became the 1px border plus a 1px outline, so choosing moves nothing.
- The queue's drop line: `--phase-building-text` became `--link` (not a phase colour).
