# Proposal

## Why

Plans are reviewed in the app (S6), but the plan viewer renders only CommonMark. Agents write ```` ```mermaid ```` diagrams (modules touched, class and sequence diagrams: this repository's own `openspec/config.yaml` asks for them) and GitHub-flavoured tables, and both show as raw text: a diagram is a scrollable code block, a table a run of `|` characters. The human judging a plan has to read them as source or open the file elsewhere.

## What Changes

- The plan viewer draws each ```` ```mermaid ```` block as a diagram, in the desktop window and on the web board alike, scaled to the column's width.
- A diagram that cannot be drawn falls back to its source, with the reason it could not be drawn. Nothing of the plan is ever hidden.
- Each diagram offers "Show source" (the block's text, toggled in place) and "Full size" (a dialog at the diagram's natural size, scrollable, with zoom in and out).
- Diagrams are drawn from untrusted text (an agent wrote it) without letting it run scripts, add links that act, or inject markup into the page.
- The plan viewer renders GitHub-flavoured markdown: tables, task lists, strikethrough and bare links.
- The diagram library is loaded only when a plan has a diagram: the board's first load does not grow.

Out of scope: dark mode (the app has a light theme only); diagrams or GFM outside the plan viewer; drawing diagrams on the server; what a click on a link in a plan does (unchanged).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-task-screen`: the plan viewer renders GitHub-flavoured markdown and draws mermaid diagrams, with a fallback to the source, "Show source" and "Full size".

## Impact

- `apps/desktop`: the plan viewer's markdown (GFM, a diagram block in place of mermaid code blocks), a diagram renderer over the `mermaid` library loaded on demand, the full-size dialog, CSS for tables and diagrams; the fake's sample plan gets a diagram and a table.
- Dependencies: `mermaid` and `remark-gfm` in `apps/desktop`. The web UI embedded in the server (`--features web-ui`) carries the extra chunks; the binary grows, the board's first load does not.
- `e2e-tests`: the fake agent's plan has a table, a diagram and a broken diagram; a new spec checks them in a real browser.
- Docs: `docs/testing.md` (the new e2e spec).
- No HTTP API, CLI or stored-file change.

```mermaid
---
title: render-rich-plan-markdown - modules touched
---
flowchart LR
  subgraph app[apps/desktop]
    screen[TaskScreen]
    viewer[PlanViewer]:::changed
    block[diagram block]:::new
    renderer[mermaid diagram renderer]:::new
    full[full-size dialog]:::new
    css[App.css]:::changed
    fake[fake sample plan]:::changed
  end
  subgraph e2e[e2e-tests]
    agent[fake agent plan]:::changed
    spec[plan-viewer spec]:::new
  end
  screen --> viewer
  viewer --> block
  block --> renderer
  block --> full
  spec --> agent
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

Colours: green = new, yellow = changed, red = removed, plain = unchanged.
